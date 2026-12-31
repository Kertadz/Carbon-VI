//! Dedicated worker for desktop volume. Queries never run on the audio thread.
use crate::{client::Client, player::Player, radio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::UI::Accessibility::IUIAutomationRangeValuePattern;

#[derive(Clone, Copy)]
pub struct Request(pub Player, pub u64, pub Option<u32>,pub u32);
pub struct Sample(pub Player, pub u64, pub Option<u32>, pub bool,pub u32);

fn percent(value: f64, min: f64, max: f64) -> Option<u32> {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return None;
    }
    Some(((value - min) * 100.0 / (max - min)).round().clamp(0.0,100.0) as u32)
}

fn app_level(range: &IUIAutomationRangeValuePattern, change: Option<u32>,player: Player,epoch:u32) -> Option<u32> {
    unsafe {
        let min = range.CurrentMinimum().ok()?;
        let max = range.CurrentMaximum().ok()?;
        let current = percent(range.CurrentValue().ok()?, min, max)?;
        if let Some(level) = change {
            if current != level {
                if !radio::current(player,epoch) {return None;}
                range.SetValue(min + (max - min) * level.min(100) as f64 / 100.0).ok()?;
            }
            // Some clients acknowledge SetValue before the slider actually moves.
            let mut observed = current;
            for delay in [0, 35, 75, 120, 160] {
                if delay > 0 { std::thread::sleep(Duration::from_millis(delay)); }
                if !radio::current(player,epoch) {return None;}
                observed = percent(range.CurrentValue().ok()?, min, max)?;
                if observed == level || (observed != current && observed.abs_diff(level) <= 1) { break; }
            }
            return Some(observed);
        }
        Some(current)
    }
}

fn merge(old: Request, new: Request) -> Request {
    if old.0 == new.0 && old.3 == new.3 && old.2.is_some() && new.2.is_none() { old } else { new }
}

pub fn spawn() -> (Sender<Request>, Receiver<Sample>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel::<Request>();
    let (out, samples) = mpsc::channel();
    let task = std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        let client = Client::new();
        let mut last = None;
        let mut slider = None;
        let mut probe = Instant::now();
        while let Ok(first) = rx.recv() {
            let Request(player, seq, change, epoch) = rx.try_iter().fold(first, merge);
            if !radio::current(player, epoch) { continue; }
            if last != Some((player,epoch)) {
                slider = None;
                probe = Instant::now();
                last = Some((player,epoch));
            }
            // The desktop apps rebuild the playback bar when their window changes.
            // Reacquire a detached control before writing, never after an uncertain write.
            let cached = slider.as_ref().and_then(|s| app_level(s, None,player,epoch));
            let detached = slider.is_some() && cached.is_none();
            if detached || (slider.is_none() && (change.is_some() || Instant::now() >= probe)) {
                slider = client.as_ref().and_then(|ui| ui.volume_slider(player));
                probe = Instant::now() + Duration::from_millis(1500);
            }
            if !radio::current(player, epoch) { continue; }
            let level = if change.is_none() && cached.is_some() { cached }
                else { slider.as_ref().and_then(|s| app_level(s, change,player,epoch)) };
            if !radio::current(player,epoch) { continue; }
            let native = level.is_some();
            // A failed read-back does not mean SetValue failed. Never adjust
            // two independent gain controls for one action.
            if (slider.is_some() || detached) && change.is_some() && level.is_none() {
                slider = None;
                probe = Instant::now();
                let _ = out.send(Sample(player,seq,None,true,epoch));
                continue;
            }
            let level = if native {
                level
            } else {
                slider = None;
                // 102 schedules a fresh sample, 103 checks that request without
                // queuing another one. Neither exposes the radio attenuation level.
                let mut value = radio::session_volume(player, change.unwrap_or(102));
                for _ in 0..20 {
                    if value.is_some() || !radio::current(player, epoch) { break; }
                    std::thread::sleep(Duration::from_millis(32));
                    value = radio::session_volume(player, 103);
                }
                value
            };
            if out.send(Sample(player, seq, level, native, epoch)).is_err() { break; }
        }
        drop(slider);
        drop(client);
        if init { unsafe { RoUninitialize() } }
    });
    (tx, samples, task)
}

#[test]
fn normalized_and_percentage_sliders() {
    assert_eq!(percent(0.43, 0.0, 1.0), Some(43));
    assert_eq!(percent(52.0, 0.0, 100.0), Some(52));
    assert_eq!(percent(20.0, 10.0, 50.0), Some(25));
    assert_eq!(percent(2.0, 3.0, 3.0), None);
    assert_eq!(percent(f64::NAN, 0.0, 1.0), None);
}

#[test]
fn coalesce_writes_without_leaking_to_another_service() {
    let old = Request(Player::Spotify, 5, Some(40), 0);
    let poll = Request(Player::Spotify, 6, None, 0);
    assert_eq!(merge(old, poll).1, 5);
    assert_eq!(merge(old, Request(Player::Spotify, 9, None, 4)).1, 9);
    assert_eq!(merge(old, Request(Player::Spotify, 7, Some(0), 0)).2, Some(0));
    assert_eq!(merge(old, Request(Player::Yandex, 8, None, 0)).2, None);
}
