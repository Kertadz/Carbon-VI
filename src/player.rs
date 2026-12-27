//! Identical names and session matching for the phone and the radio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Player {
    #[default]
    Spotify = 0,
    Yandex = 1,
}

impl Player {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "spotify" => Some(Self::Spotify),
            "yandex" => Some(Self::Yandex),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Spotify => "spotify",
            Self::Yandex => "yandex",
        }
    }

    pub fn cache(self) -> &'static str {
        match self {
            Self::Spotify => "smtc_session.txt",
            Self::Yandex => "smtc_yandex.txt",
        }
    }

    pub fn executable(self, name: &str) -> bool {
        match self {
            Self::Spotify => name.eq_ignore_ascii_case("spotify.exe"),
            Self::Yandex => matches!(
                name.to_lowercase().as_str(),
                "яндекс музыка.exe" | "яндекс.музыка.exe" | "yandex music.exe"
                    | "yandexmusic.exe" | "yandex-music.exe" | "yandex.music.exe"
            ),
        }
    }

    pub fn session(self, id: &str) -> bool {
        let id = id.to_lowercase();
        match self {
            Self::Spotify => id.contains("spotify"),
            Self::Yandex => {
                let key = id.replace(['.', ' ', '_', '-'], "");
                key.contains("yandexmusic") || key.contains("яндексмузыка")
                    || key.contains("yandexdesktopmusic") || key.contains("musicyandex")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Player::*;

    #[test]
    fn only_the_requested_player_is_selected() {
        for name in ["Яндекс Музыка.exe", "YANDEX MUSIC.EXE", "YandexMusic.exe"] {
            assert!(Yandex.executable(name));
            assert!(!Spotify.executable(name));
        }
        for name in ["browser.exe", "Yandex.exe", "Spotify.exe", "music.exe", "update.exe"] {
            assert!(!Yandex.executable(name));
        }
        for id in ["ru.yandex.music", "Яндекс Музыка", "A025C540.Yandex.Music_ab!App"] {
            assert!(Yandex.session(id));
            assert!(!Spotify.session(id));
        }
        for id in ["SpotifyAB.SpotifyMusic", "Yandex.Browser", "Chromium.876", "OtherMusic"] {
            assert!(!Yandex.session(id));
        }
        assert_ne!(Yandex.cache(), Spotify.cache());
        assert_eq!(super::Player::parse(Yandex.name()), Some(Yandex));
        assert_eq!(super::Player::parse("browser"), None);
    }
}
