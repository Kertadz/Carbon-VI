//! Playback state shared between the Spotify radio and the phone.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use crate::player::Player;
use std::sync::Mutex;
use std::time::Instant;
static SOURCE: AtomicU32 = AtomicU32::new(0);
static REQUEST: Mutex<Option<(Player, Instant)>> = Mutex::new(None);
static SWITCHING: AtomicBool = AtomicBool::new(false);
pub const DUO: bool = !cfg!(any(feature = "spotify-only", feature = "yandex-only"))
    && (!cfg!(feature = "light") || cfg!(feature = "light-duo"));
pub const PLAYER_FILE: &str = if cfg!(feature = "light") { "CarbonVI-Light.player.txt" } else { "player.txt" };

fn initial_player(saved: &str) -> Player {
    if DUO {
        Player::parse(saved).unwrap_or_default()
    } else if cfg!(feature = "yandex-only") {
        Player::Yandex
    } else {
        Player::Spotify
    }
}

pub fn generation() -> u32 {
    SOURCE.load(Ordering::Acquire)
}

#[no_mangle]
pub extern "system" fn carbon_vi_epoch() -> u32 { generation() }

pub fn player() -> Player {
    if generation() & 1 == 1 { Player::Yandex } else { Player::Spotify }
}

pub fn activate(source: Player) {
    let next = (generation() & !1).wrapping_add(2) | source as u32;
    // Light uses one radio level for both players.
    if !cfg!(feature = "light") {
        VOLUME.store(100, Ordering::Release);
    }
    SOURCE.store(next, Ordering::Release);
}

#[cfg(not(feature = "light"))]
#[no_mangle]
pub extern "system" fn carbon_vi_select_player(id: u32) -> u32 {
    if !DUO { return 0; }
    let source = match id {
        0 => Player::Spotify,
        1 => Player::Yandex,
        _ => return 0,
    };
    let Ok(mut pending) = REQUEST.lock() else { return 0 };
    if SWITCHING.swap(true, Ordering::AcqRel) { return 0; }
    *pending = Some((source, Instant::now()));
    1
}

pub fn switch_request() -> Option<(Player, Instant)> {
    REQUEST.lock().ok()?.take()
}

pub fn finish_switch() {
    SWITCHING.store(false, Ordering::Release);
}
static AUTOPLAY: AtomicU32 = AtomicU32::new(3);
pub fn autoplay() -> bool { AUTOPLAY.load(Ordering::Acquire) & (1 << player() as u32) != 0 }
pub fn switching() -> bool { SWITCHING.load(Ordering::Acquire) }
#[no_mangle]
pub extern "system" fn carbon_vi_autoplay(mask: u32) {
    AUTOPLAY.store(mask & 3, Ordering::Release);
}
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
    level
}

pub fn enable() {
    let saved = if DUO {
        std::fs::read_to_string(crate::data_dir().join(PLAYER_FILE)).unwrap_or_default()
    } else { String::new() };
    activate(initial_player(&saved));
    crate::log(&format!("Carbon VI player: {} (duo={DUO})", player().name()));
    ENABLED.store(true, Ordering::Release);
}

pub fn app_exe(name: &str) -> bool {
    player().executable(name)
}

#[no_mangle]
pub extern "system" fn carbon_vi_direct_output(active: u32) {
    let active = active != 0;
    if DIRECT.swap(active, Ordering::AcqRel) != active {
        crate::inject::discard_radio();
        crate::log(if active { "Carbon VI: using Windows output" } else { "Carbon VI: using game radio output" });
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
        | ((player() as u32) << 13)
        | ((SWITCHING.load(Ordering::Acquire) as u32) << 14)
        | ((DUO as u32) << 15)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edition_selects_only_supported_players() {
        if cfg!(feature = "yandex-only") {
            assert_eq!(initial_player("spotify"), Player::Yandex);
            assert!(initial_player("").executable("Яндекс Музыка.exe"));
            assert!(!initial_player("").executable("Spotify.exe"));
        } else {
            assert_eq!(initial_player(""), Player::Spotify);
            assert_eq!(initial_player("yandex"), if DUO { Player::Yandex } else { Player::Spotify });
        }
        #[cfg(not(feature = "light"))]
        if !DUO {
            assert_eq!(carbon_vi_select_player(0), 0);
            assert_eq!(carbon_vi_select_player(1), 0);
        }
        assert!(!app_exe("browser.exe"));
    }
}
