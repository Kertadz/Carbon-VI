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
            crate::smtc::spotify_windows().into_iter().find_map(|hwnd| {
                self.automation
                    .ElementFromHandle(hwnd)
                    .ok()?
                    .FindFirst(TreeScope_Descendants, &both)
                    .ok()
            })
        }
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

    pub fn toggle(&self, mode: Mode) -> bool {
        let Some(element) = self.mode_element(mode) else {
            return false;
        };
        unsafe {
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
            let ok = client.toggle(mode);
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
            let current = media.now().map(|n| (n.shuffle, n.repeat));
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
