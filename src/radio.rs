//! Public ABI of our companion CarbonVI.asi, loaded by VODKA for this session.
//! The phone does not load native mods. A disabled radio remains disabled.
use std::ffi::c_void;
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}
fn module() -> *mut c_void {
    unsafe { GetModuleHandleW(windows::core::w!("CarbonVI.asi").as_ptr()) }
}
fn export(name: &'static [u8]) -> Option<*mut c_void> {
    let module = module();
    if module.is_null() {
        return None;
    }
    let addr = unsafe { GetProcAddress(module, name.as_ptr()) };
    (!addr.is_null()).then_some(addr)
}
pub fn read() -> Status {
    let Some(addr) = export(b"carbon_vi_status\0") else {
        return Status(0);
    };
    let f: extern "system" fn() -> u32 = unsafe { std::mem::transmute(addr) };
    Status(f())
}
pub fn epoch() -> u32 {
    let Some(addr) = export(b"carbon_vi_epoch\0") else { return 0 };
    let f: extern "system" fn() -> u32 = unsafe { std::mem::transmute(addr) };
    f()
}
pub fn current(player: crate::player::Player, epoch: u32) -> bool {
    let status = read();
    !status.switching() && status.player() == player && self::epoch() == epoch
}
pub fn controller() -> u64 {
    let Some(addr) = export(b"carbon_vi_controller\0") else {
        return 0;
    };
    let f: extern "system" fn() -> u64 = unsafe { std::mem::transmute(addr) };
    f()
}
pub fn session_volume(player: crate::player::Player, level: Option<u32>) -> Option<u32> {
    let addr = export(b"carbon_vi_session_volume\0")?;
    let f: extern "system" fn(u32, u32) -> u32 = unsafe { std::mem::transmute(addr) };
    let value = f(player as u32, level.unwrap_or(101));
    (value <= 100).then_some(value)
}

pub fn autoplay(mask: u32) {
    if let Some(addr) = export(b"carbon_vi_autoplay\0") {
        let f: extern "system" fn(u32) = unsafe { std::mem::transmute(addr) };
        f(mask)
    }
}
pub fn cancel_start() {
    if let Some(addr) = export(b"carbon_vi_cancel_start\0") {
        let f: extern "system" fn() = unsafe { std::mem::transmute(addr) };
        f()
    }
}
pub fn radio_play(player: crate::player::Player) -> bool {
    let Some(addr) = export(b"carbon_vi_radio_play\0") else { return false };
    let f: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(addr) };
    f(player as u32) == 1
}

pub fn select_direct(active: bool) -> bool {
    let Some(addr) = export(b"carbon_vi_direct_output\0") else {
        return false;
    };
    let f: extern "system" fn(u32) = unsafe { std::mem::transmute(addr) };
    f(u32::from(active));
    true
}
pub fn select_player(source: crate::player::Player) -> bool {
    let Some(addr) = export(b"carbon_vi_select_player\0") else {
        return false;
    };
    let f: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(addr) };
    f(source as u32) == 1
}
pub fn station_step(phase: u32) -> u32 {
    let Some(addr) = export(b"carbon_vi_station_step\0") else {
        return 0;
    };
    let f: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(addr) };
    f(phase)
}

#[derive(Clone, Copy)]
pub struct Status(u32);
impl Status {
    pub fn player(self) -> crate::player::Player {
        if self.0 & (1 << 13) != 0 {
            crate::player::Player::Yandex
        } else {
            crate::player::Player::Spotify
        }
    }
    pub fn switching(self) -> bool {
        self.0 & (1 << 14) != 0
    }
    pub fn duo(self) -> bool {
        self.0 & (1 << 15) != 0
    }
    pub fn enabled(self) -> bool {
        self.0 & 1 != 0
    }
    // The muted Spotify session can be ready before it emits any audio.
    pub fn can_play(self) -> bool {
        self.enabled() && (self.direct() || self.routed())
    }
    pub fn can_wake(self) -> bool {
        self.enabled() && self.station_ready() && self.player_selected()
            && !self.direct() && !self.switching() && !self.routed()
    }
    pub fn routed(self) -> bool {
        !self.direct() && self.station_ready() && self.0 & 8 != 0
    }
    pub fn direct(self) -> bool {
        self.0 & (1 << 12) != 0
    }
    pub fn player_selected(self) -> bool {
        self.0 & (1 << 9) != 0
    }
    pub fn station_available(self) -> bool {
        self.enabled() && self.0 & 256 != 0
    }
    pub fn station_ready(self) -> bool {
        self.0 & (16 | 64 | 128) == (16 | 64 | 128)
    }
    pub fn hint(self) -> &'static str {
        if !self.enabled() {
            "Включите мод Carbon VI"
        } else if self.direct() {
            "Напрямую через Windows"
        } else if self.0 & 128 == 0 {
            "Радио ещё не готово"
        } else if self.0 & 64 == 0 {
            "Выберите радио Carbon VI"
        } else if self.0 & 16 == 0 {
            "Запустите плеер на ПК"
        } else if self.routed() {
            "В эфире"
        } else {
            "Ожидание звука радио"
        }
    }
}
pub fn needs_audio(cmd: &str) -> bool {
    matches!(cmd, "toggle" | "prev" | "next" | "seek")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radio_playback_waits_for_the_audio_route() {
        let selected = Status(1 | 128 | 16 | 64 | (1 << 9));
        assert!(selected.player_selected() && !selected.can_play() && selected.can_wake());
        for bit in [8, 1 << 12, 1 << 14] { assert!(!Status(selected.0 | bit).can_wake()); }
        for bit in [1, 16, 64, 128, 1 << 9] { assert!(!Status(selected.0 & !bit).can_wake()); }
        assert!(Status(selected.0 | 8).can_play());
        assert!(!Status(1 | 64 | 8).player_selected());
        assert!(!Status(1 | 128 | 16).can_play());
        assert!(!Status(1 | 128 | 64).can_play());
        assert!(!Status(0).can_play());
        assert!(needs_audio("toggle") && needs_audio("next"));
        assert!(!needs_audio("pause") && !needs_audio("recommendations"));
    }
    #[test]
    fn direct_playback_does_not_require_a_station() {
        assert!(Status(1 | (1 << 12)).can_play());
        let both = Status(1 | 128 | 16 | 64 | 8 | (1 << 12));
        assert!(both.direct() && !both.routed());
        assert!(!Status(1 << 12).can_play());
    }
}
