//! Only the controls on Spotify Desktop's playback bar. No keyboard injection or window activation.
use windows::core::{Interface, BSTR};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

pub(crate) struct Client {
    automation: IUIAutomation,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Mode {
    Shuffle,
    Repeat,
}

impl Client {
    pub fn new() -> Option<Self> {
        unsafe {
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
            if let Ok(settings) = automation.cast::<IUIAutomation2>() {
                let _ = settings.SetConnectionTimeout(450);
                let _ = settings.SetTransactionTimeout(600);
            }
            Some(Self { automation })
        }
    }

    fn named(&self, names: &[&str], kind: UIA_CONTROLTYPE_ID) -> Option<IUIAutomationElement> {
        unsafe {
            let group = self
                .automation
                .CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0))
                .ok()?;
            let mut names = names.iter();
            let condition = |name| {
                self.automation
                    .CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(BSTR::from(name)))
            };
            let mut filter = condition(*names.next()?).ok()?;
            for name in names {
                filter = self
                    .automation
                    .CreateOrCondition(&filter, &condition(*name).ok()?)
                    .ok()?;
            }
            let both = self.automation.CreateAndCondition(&group, &filter).ok()?;
            crate::smtc::player_windows(crate::player::Player::Spotify).into_iter().find_map(|hwnd| {
                self.automation
                    .ElementFromHandle(hwnd)
                    .ok()?
                    .FindFirst(TreeScope_Descendants, &both)
                    .ok()
            })
        }
    }

    // Only named volume sliders in windows belonging to the selected player.
    // Avoid seek bars and the system-wide output control.
    pub(crate) fn volume_slider(&self, player: crate::player::Player) -> Option<IUIAutomationRangeValuePattern> {
        unsafe {
            let filter = self.automation.CreatePropertyCondition(
                UIA_ControlTypePropertyId, &VARIANT::from(UIA_SliderControlTypeId.0)
            ).ok()?;
            for hwnd in crate::smtc::player_windows(player) {
                let Ok(window) = self.automation.ElementFromHandle(hwnd) else { continue };
                let Ok(sliders) = window.FindAll(TreeScope_Descendants, &filter) else { continue };
                for i in 0..sliders.Length().unwrap_or(0).min(32) {
                    let Ok(slider) = sliders.GetElement(i) else { continue };
                    let name = slider.CurrentName().map(|n| n.to_string()).unwrap_or_default();
                    let id = slider.CurrentAutomationId().map(|v| v.to_string()).unwrap_or_default();
                    if !is_volume(&name, &id) { continue; }
                    let Ok(range) = slider.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(
                        UIA_RangeValuePatternId
                    ) else { continue };
                    if range.CurrentIsReadOnly().is_ok_and(|v| !v.as_bool()) {
                        return Some(range);
                    }
                }
            }
        }
        None
    }

    // Only an explicit add action on the current-song bar is safe.
    // Generic hearts, playlist rows and toggles may remove a previous like.
    pub fn favorite(&self, player: crate::player::Player, epoch: u32) -> bool {
        let find = || -> Option<IUIAutomationInvokePattern> {
            unsafe {
                let condition = self.automation.CreatePropertyCondition(
                    UIA_ControlTypePropertyId, &VARIANT::from(UIA_GroupControlTypeId.0)).ok()?;
                let buttons = self.automation.CreatePropertyCondition(
                    UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0)).ok()?;
                for hwnd in crate::smtc::player_windows(player) {
                    let groups = self.automation.ElementFromHandle(hwnd).ok()?
                        .FindAll(TreeScope_Descendants, &condition).ok()?;
                    for i in 0..groups.Length().ok()?.min(128) {
                        let group = groups.GetElement(i).ok()?;
                        if !matches!(group.CurrentName().ok()?.to_string().to_lowercase().as_str(),
                            "now playing" | "now playing bar" | "player controls" | "сейчас играет" |
                            "текущий трек" | "элементы управления плеером" | "плеер") { continue; }
                        let items = group.FindAll(TreeScope_Descendants, &buttons).ok()?;
                        for j in 0..items.Length().ok()?.min(32) {
                            let item = items.GetElement(j).ok()?;
                            if add_action(&item.CurrentName().ok()?.to_string()) && item.CurrentIsEnabled().ok()?.as_bool() {
                                return item.GetCurrentPatternAs(UIA_InvokePatternId).ok();
                            }
                        }
                    }
                }
            }
            None
        };
        find().is_some_and(|action| crate::radio::current(player,epoch) && unsafe { action.Invoke().is_ok() })
    }

    fn mode_element(&self, mode: Mode) -> Option<IUIAutomationElement> {
        let controls = self.named(
            &["Элементы управления плеером", "Player controls"],
            UIA_GroupControlTypeId,
        )?;
        unsafe {
            let condition = self.automation.CreateTrueCondition().ok()?;
            let elements = controls.FindAll(TreeScope_Descendants, &condition).ok()?;
            (0..elements.Length().ok()?.min(32)).find_map(|index| {
                let item = elements.GetElement(index).ok()?;
                let kind = item.CurrentControlType().ok()?;
                if kind != UIA_ButtonControlTypeId && kind != UIA_CheckBoxControlTypeId {
                    return None;
                }
                let name = item.CurrentName().ok()?.to_string().to_lowercase();
                let matches = match mode {
                    Mode::Shuffle => name.contains("shuffle") || name.contains("случайный порядок"),
                    Mode::Repeat => name.contains("repeat") || name.contains("повтор"),
                };
                matches.then_some(item)
            })
        }
    }

    pub fn mode(&self, mode: Mode) -> Option<u8> {
        let element = self.mode_element(mode)?;
        unsafe {
            let name = element.CurrentName().ok()?.to_string().to_lowercase();
            let value = element
                .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                .ok()
                .and_then(|toggle| toggle.CurrentToggleState().ok());
            if matches!(mode, Mode::Repeat) {
                return match name.trim() {
                    "повторять" | "enable repeat" | "turn on repeat" => Some(0),
                    "повторять один трек" | "enable repeat one" => Some(1),
                    "не повторять" | "disable repeat" | "turn off repeat" => Some(2),
                    _ => None,
                };
            }
            let off_action = ["disable", "turn off", "выключить", "отключить"]
                .iter()
                .any(|label| name.contains(label));
            if off_action {
                return Some(1);
            }
            if ["enable", "turn on", "включить"]
                .iter()
                .any(|label| name.contains(label))
            {
                return Some(0);
            }
            value.map(|state| u8::from(state == ToggleState_On))
        }
    }

    pub fn toggle(&self, mode: Mode, epoch: u32) -> bool {
        let Some(element) = self.mode_element(mode) else {
            return false;
        };
        unsafe {
            if !crate::radio::current(crate::player::Player::Spotify,epoch) { return false; }
            if let Ok(invoke) =
                element.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
            {
                return invoke.Invoke().is_ok();
            }
            element
                .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                .is_ok_and(|toggle| toggle.Toggle().is_ok())
        }
    }
}

fn add_action(name: &str) -> bool {
    matches!(name.trim().to_lowercase().as_str(), "add to liked songs" | "save to liked songs" |
        "add to favorites" | "добавить в любимые треки" | "добавить в избранное" | "добавить в коллекцию")
}
#[test]
fn likes_are_add_only() {
    assert!(add_action("Add to Liked Songs"));
    assert!(add_action("Добавить в избранное"));
    for label in ["Like", "Мне нравится", "Remove from Liked Songs", "Убрать из коллекции"] {
        assert!(!add_action(label));
    }
}

fn is_volume(name: &str, id: &str) -> bool {
    [name, id].iter().any(|label| {
        let lower = label.to_lowercase();
        (lower.contains("volume") || lower.contains("громк"))
            && !lower.contains("system") && !lower.contains("систем")
    })
}

#[test]
fn distinguishes_volume_from_other_sliders() {
    assert!(is_volume("Громкость", ""));
    assert!(is_volume("", "volume-bar"));
    assert!(!is_volume("Position", "seekbar"));
    assert!(!is_volume("System volume", ""));
    assert!(!is_volume("", ""));
}

#[cfg(test)]
#[test]
#[ignore = "requires a Spotify Desktop session"]
fn live_spotify_playback_modes() {
    use std::{thread, time::Duration};
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    unsafe { RoInitialize(RO_INIT_MULTITHREADED).unwrap() };
    let client = Client::new().unwrap();
    let mut media = crate::smtc::Smtc::default();
    let mut passed = true;
    for (mode, count) in [(Mode::Shuffle, 2), (Mode::Repeat, 3)] {
        let initial = client.mode(mode).expect("Spotify control state");
        let mut history = vec![initial];
        for _ in 0..count {
            let ok = client.toggle(mode,crate::radio::epoch());
            let previous = *history.last().unwrap();
            let value = (0..15)
                .find_map(|_| {
                    thread::sleep(Duration::from_millis(100));
                    client.mode(mode).filter(|value| *value != previous)
                })
                .unwrap_or(previous);
            history.push(value);
            let label = client
                .mode_element(mode)
                .and_then(|element| unsafe { element.CurrentName().ok() });
            let current = media.now(&mut crate::smtc::CoverWorker::new()).map(|n| (n.shuffle, n.repeat));
            println!("{mode:?}: invoked={ok}, state={value}, label={label:?}, current={current:?}");
            if value == initial || !ok {
                break;
            }
        }
        println!("{mode:?}: {history:?}");
        passed &= history.last() == Some(&initial);
        passed &= history[1..].iter().any(|value| *value != initial);
    }
    drop(media);
    drop(client);
    unsafe { RoUninitialize() };
    assert!(
        passed,
        "both Spotify controls should change and be restored"
    );
}
