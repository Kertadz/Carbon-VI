//! Add only the current track in the selected desktop player.
use crate::{player::Player, smtc::player_windows};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Outcome { Saved, Already, Sent, Unavailable, Changed }

impl Outcome {
    pub fn code(self) -> &'static str {
        match self {
            Self::Saved => "saved",
            Self::Already => "already",
            Self::Sent => "sent",
            Self::Unavailable => "unavailable",
            Self::Changed => "changed",
        }
    }
}

fn playback_bar(name: &str, title: &str) -> bool {
    let name = name.trim().to_lowercase();
    if matches!(name.as_str(), "now playing" | "now playing bar" | "player controls" |
        "playback controls" | "player" | "сейчас играет" | "текущий трек" | "плеер" |
        "панель воспроизведения" | "элементы управления плеером" | "управление плеером") {
        return true;
    }
    ["now playing:", "сейчас играет:", "текущий трек:"].iter().any(|prefix| {
        name.strip_prefix(prefix).and_then(|s| s.trim().strip_prefix(&title.trim().to_lowercase()))
            .is_some_and(|rest| rest.is_empty() || [" by ", " — ", " - ", ", ", " • ", " · "]
                .iter().any(|separator| rest.starts_with(separator)))
    })
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Action { Add, Toggle, Saved }

fn action(name: &str, checked: Option<bool>) -> Option<Action> {
    let name = name.trim().to_lowercase();
    match name.as_str() {
        "remove from liked songs" | "remove from favorites" | "remove from your library" |
        "added to liked songs" | "saved to your library" | "added to your library" |
        "удалить из любимых треков" | "убрать из любимых треков" | "убрать из избранного" |
        "удалить из избранного" | "убрать из коллекции" | "удалить из коллекции" |
        "удалить из медиатеки" | "убрать из медиатеки" | "снять лайк" => Some(Action::Saved),
        "add to liked songs" | "save to liked songs" | "add to favorites" | "save to your library" |
        "add to your library" | "добавить в любимые треки" | "добавить в избранное" |
        "добавить в коллекцию" | "добавить в медиатеку" | "сохранить в медиатеке" |
        "добавить в любимое" | "поставить лайк" => Some(if checked == Some(true) { Action::Saved } else { Action::Add }),
        // A generic heart might remove a like. Require a readable toggle.
        "like" | "like track" | "like song" | "мне нравится" | "нравится" | "лайк" =>
            checked.map(|on| if on { Action::Saved } else { Action::Toggle }),
        _ => None,
    }
}

unsafe fn inspect(item: &IUIAutomationElement) -> Option<Action> {
    let name = item.CurrentName().ok()?.to_string();
    if action(&name, Some(false)).is_none() { return None; }
    let checked = item.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
        .and_then(|toggle| toggle.CurrentToggleState()).ok().and_then(|state| {
            if state == ToggleState_On { Some(true) }
            else if state == ToggleState_Off { Some(false) }
            else { None }
        });
    action(&name, checked)
}

unsafe fn find(ui: &IUIAutomation, player: Player, title: &str) -> Option<IUIAutomationElement> {
    let kind = |id: UIA_CONTROLTYPE_ID| ui.CreatePropertyCondition(
        UIA_ControlTypePropertyId, &VARIANT::from(id.0)).ok();
    let bars = ui.CreateOrCondition(&kind(UIA_GroupControlTypeId)?, &kind(UIA_ToolBarControlTypeId)?).ok()?;
    let bars = ui.CreateOrCondition(&bars, &kind(UIA_PaneControlTypeId)?).ok()?;
    let buttons = ui.CreateOrCondition(&kind(UIA_ButtonControlTypeId)?, &kind(UIA_CheckBoxControlTypeId)?).ok()?;
    let cache = ui.CreateCacheRequest().ok()?;
    cache.AddProperty(UIA_NamePropertyId).ok()?;
    cache.AddProperty(UIA_AutomationIdPropertyId).ok()?;
    for hwnd in player_windows(player) {
        let Ok(window) = ui.ElementFromHandle(hwnd) else { continue };
        let Ok(groups) = window.FindAllBuildCache(TreeScope_Descendants, &bars, &cache) else { continue };
        for i in 0..groups.Length().unwrap_or(0) {
            let Ok(group) = groups.GetElement(i) else { continue };
            let named = group.CachedName().is_ok_and(|s| playback_bar(&s.to_string(), title));
            let identified = group.CachedAutomationId().is_ok_and(|v| matches!(
                v.to_string().to_lowercase().as_str(),
                "now-playing-bar" | "now-playing-widget" | "player-bar" | "playerbar" | "playback-bar"));
            if !named && !identified { continue; }
            let Ok(items) = group.FindAll(TreeScope_Descendants, &buttons) else { continue };
            let count = items.Length().unwrap_or(0);
            if count > 40 { continue; }
            let mut found = None;
            for j in 0..count {
                let Ok(item) = items.GetElement(j) else { continue };
                if inspect(&item).is_some() {
                    if found.is_some() { return None; }
                    found = Some(item);
                }
            }
            if found.is_some() { return found; }
        }
    }
    None
}

pub(crate) fn add(ui: &IUIAutomation, player: Player, title: &str, mut current: impl FnMut() -> bool) -> Outcome {
    use Outcome::*;
    if title.trim().is_empty() || !current() { return Changed; }
    unsafe {
        let Some(item) = find(ui, player, title) else { return Unavailable };
        // Searching a desktop accessibility tree can take several polls.
        if !current() { return Changed; }
        let Some(which) = inspect(&item) else { return Unavailable };
        if which == Action::Saved { return Already; }
        if !item.CurrentIsEnabled().is_ok_and(|v| v.as_bool()) { return Unavailable; }
        let sent = match which {
            Action::Add => item.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .and_then(|p| p.Invoke()),
            Action::Toggle => item.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                .and_then(|p| p.Toggle()),
            Action::Saved => unreachable!(),
        };
        if sent.is_err() { return Unavailable; }
        // Never repeat an unconfirmed click. A second click can undo the first.
        for delay in [80, 160, 240] {
            std::thread::sleep(std::time::Duration::from_millis(delay));
            if inspect(&item) == Some(Action::Saved) {
                return if current() { Saved } else { Changed };
            }
        }
        Sent
    }
}

#[test]
fn recognizes_current_song_controls_only() {
    assert!(playback_bar("Now playing: Waves by Band", "Waves"));
    assert!(playback_bar("Сейчас играет: Лето — Группа", "Лето"));
    assert!(!playback_bar("Now playing: Waves 2", "Winter"));
    assert!(!playback_bar("Now playing: Waves 2", "Waves"));
    assert!(!playback_bar("Now playing: Wavelength", "Wave"));
    assert!(!playback_bar("Liked Songs", "Song"));
}

#[test]
fn favorites_are_add_only() {
    for name in ["Add to Liked Songs", "Добавить в избранное", "Добавить в коллекцию"] {
        assert_eq!(action(name, None), Some(Action::Add));
        assert_eq!(action(name, Some(true)), Some(Action::Saved));
    }
    for name in ["Like", "Мне нравится"] {
        assert_eq!(action(name, None), None);
        assert_eq!(action(name, Some(false)), Some(Action::Toggle));
        assert_eq!(action(name, Some(true)), Some(Action::Saved));
    }
    for name in ["Remove from Liked Songs", "Убрать из коллекции", "Снять лайк"] {
        assert_eq!(action(name, Some(false)), Some(Action::Saved));
    }
    assert_eq!(action("Dislike", None), None);
    assert_eq!(action("Add to playlist", None), None);
}
