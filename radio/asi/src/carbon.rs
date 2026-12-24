//! Playback state shared between the Spotify radio and the phone.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
static ENABLED: AtomicBool = AtomicBool::new(false);
static DIRECT: AtomicBool = AtomicBool::new(false);
static VOLUME: AtomicU32 = AtomicU32::new(100);
#[no_mangle]
pub extern "system" fn carbon_vi_output_volume(volume: u32) -> u32 {
    if volume <= 100 {
        VOLUME.store(volume, Ordering::Release);
    }
    VOLUME.load(Ordering::Acquire)
}

pub fn gain() -> f32 {
    let level = VOLUME.load(Ordering::Relaxed) as f32 / 100.0;
    level * level
}

#[cfg(not(feature = "light"))]
pub fn configured() -> bool {
    crate::our_dir().join("CarbonVI/spotify.enabled").is_file()
}

pub fn enable() {
    ENABLED.store(true, Ordering::Release);
}

pub fn app_exe(name: &str) -> bool {
    name.eq_ignore_ascii_case("Spotify.exe")
}

#[no_mangle]
pub extern "system" fn carbon_vi_direct_output(active: u32) {
    let active = active != 0;
    if DIRECT.swap(active, Ordering::AcqRel) != active {
        crate::inject::discard_radio();
        crate::log(if active { "Carbon VI: using Spotify's Windows output" } else { "Carbon VI: using game radio output" });
    }
}

pub fn direct() -> bool {
    DIRECT.load(Ordering::Acquire)
}

#[no_mangle]
pub extern "system" fn carbon_vi_status() -> u32 {
    let installed = crate::inject::installed();
    let capture = crate::beat::available();
    let tuned = crate::link::tuned();
    let direct = direct();
    let routed = !direct && installed && capture && crate::link::routed();
    ENABLED.load(Ordering::Acquire) as u32
        | ((routed as u32) << 3)
        | (((installed && capture) as u32) << 4)
        | ((tuned as u32) << 6)
        | ((installed as u32) << 7)
        | (((crate::setup::CLONE.load(Ordering::Acquire) != 0) as u32) << 8)
        | ((crate::link::player_selected() as u32) << 9)
        | ((direct as u32) << 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_spotify_desktop() {
        assert!(app_exe("Spotify.EXE"));
        assert!(!app_exe("browser.exe"));
    }
}
