use crate::{
    client::{Client, Mode},
    input::Worker as InputWorker,
    player::Player,
    smtc::{Now, Smtc},
};
use serde_json::{json, Value};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

fn announce(error: bool) {
    let radio = crate::radio::read();
    let services = if !radio.enabled() {
        vec![]
    } else if radio.duo() {
        vec!["spotify", "yandex"]
    } else {
        vec![radio.player().name()]
    };
    crate::emit("carbon:reply", &json!({
        "services":services, "selected":radio.player().name(), "language":system_language(),
        "selectionFailed":error, "direct":radio.direct()
    }).to_string());
}

fn system_language() -> &'static str {
    let lang = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    if lang & 0x03ff == 0x19 {
        "ru"
    } else {
        "en"
    }
}
pub(crate) fn deliver(seq: u64, mut v: Value) {
    if v["state"] == true {
        let r = crate::radio::read();
        v["routed"] = json!(r.routed());
        v["can_play"] = json!(r.can_play());
        v["tuned"] = json!(r.player_selected());
        v["cold"] = json!(r.can_wake());
        v["ready"] = json!(r.station_available());
    }
    v["service"] = json!(crate::radio::read().player().name());
    v["seq"] = json!(seq);
    let s = v.to_string();
    if s.len() <= 32768 {
        crate::emit("carbon:reply", &s)
    }
}
enum MediaRequest {
    Poll(Player),
    History(Player),
    Favorite(Player, u64, String, String, Instant),
    Mode(Player, u64, Mode),
}

fn media_reader() -> (
    mpsc::SyncSender<(u32, MediaRequest)>,
    Receiver<(u32,Player, u64, Value)>,
    std::thread::JoinHandle<()>,
) {
    let (request, work) = mpsc::sync_channel(1);
    let (result, snapshots) = mpsc::channel();
    let task = std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        let mut sm = Smtc::default();
        let mut art = crate::smtc::CoverWorker::new();
        let client = Client::new();
        let mut fallback = (None::<bool>, None::<u8>);
        let mut refresh = Instant::now();
        let mut last_epoch = None;
        while let Ok((epoch,request)) = work.recv() {
            let player = match &request {
                MediaRequest::History(p) | MediaRequest::Favorite(p, ..) | MediaRequest::Poll(p) | MediaRequest::Mode(p, ..) => *p,
            };
            if !crate::radio::current(player, epoch) { continue; }
            if player != sm.player || last_epoch != Some(epoch) {
                last_epoch = Some(epoch);
                sm = Smtc::for_player(player);
                fallback = (None, None);
                refresh = Instant::now();
            }
            let mut probe = (false, false);
            let desktop = client.as_ref();
            let client = desktop.filter(|_| player == Player::Spotify);
            let reply = match request {
                MediaRequest::History(_) => {
                    let Some((title,artist)) = sm.playing_track() else {continue};
                    (0, json!({"recent":true,"title":title,"artist":artist,"playing":true}))
                }
                MediaRequest::Poll(_) => {
                    let sampled = Instant::now();
                    let now = sm.now(&mut art).map(|n| (sampled, n));
                    let mut data = state(player, now.as_ref());
                    if client.is_some() && data["desktop"] == true {
                        probe = (data["shuffle"].is_null(), data["repeatMode"].is_null());
                        if probe.0 { data["shuffle"] = json!(fallback.0); }
                        if probe.1 { data["repeatMode"] = json!(fallback.1); }
                    }
                    (0, data)
                }
                MediaRequest::Favorite(_, seq, title, artist, sent) => {
                    use crate::favorites::Outcome;
                    let status = desktop.map_or(Outcome::Unavailable, |ui| {
                        crate::favorites::add(&ui.automation, player, &title, || {
                            sm.track_matches(&title, &artist) && crate::radio::current(player, epoch)
                                && sent.elapsed() < Duration::from_secs(4)
                        })
                    });
                    (seq, json!({"favoriteResult":true,"status":status.code(),
                        "ok":matches!(status, Outcome::Saved | Outcome::Already | Outcome::Sent)}))
                }
                MediaRequest::Mode(_, seq, mode) => {
                    refresh = Instant::now();
                    let ok = client.is_some_and(|client| client.toggle(mode,epoch))
                        || crate::radio::current(player, epoch) && match mode {
                            Mode::Shuffle => sm.toggle_shuffle(),
                            Mode::Repeat => sm.cycle_repeat(),
                        } == Some(true);
                    (
                        seq,
                        if ok {
                            json!({"ok":true})
                        } else {
                            json!({"ok":false,"msg":"Команда недоступна"})
                        },
                    )
                }
            };
            if result.send((epoch,player, reply.0, reply.1)).is_err() {
                break;
            }
            // Deliver the track first. Accessibility queries can take hundreds
            // of milliseconds and should not run on every position update.
            if let Some(client) = client.filter(|_| Instant::now() >= refresh && (probe.0 || probe.1)) {
                if probe.0 { fallback.0 = client.mode(Mode::Shuffle).map(|v| v != 0); }
                if probe.1 { fallback.1 = client.mode(Mode::Repeat); }
                refresh = Instant::now() + Duration::from_secs(5);
            }
        }
        drop(art);
        drop(sm);
        drop(client);
        if init {
            unsafe { RoUninitialize() }
        }
    });
    (request, snapshots, task)
}

fn state(player: Player, media: Option<&(Instant, Now)>) -> Value {
    let recent = media.filter(|(t, _)| t.elapsed() < Duration::from_secs(3));
    let desktop = recent.is_some() || !crate::smtc::player_windows(player).is_empty();
    let mut state = json!({"state":true,"desktop":desktop,
        "title":"","artist":"","cover":"","progress":0,"duration":0,"playing":false});
    if let Some((sampled, now)) = recent.filter(|(_, now)| !now.title.is_empty()) {
        let elapsed = if now.playing {
            sampled.elapsed().as_millis() as i64
        } else {
            0
        };
        let duration = if now.timing {
            now.duration_ms.max(0)
        } else {
            0
        };
        state["title"] = json!(now.title);
        state["artist"] = json!(now.artist);
        state["cover"] = json!(now.cover);
        state["tint"] = json!(now.tint);
        state["timing"] = json!(now.timing);
        state["duration"] = json!(duration);
        state["progress"] = json!((now.progress_ms + elapsed).clamp(0, duration));
        state["playing"] = json!(now.playing);
        state["shuffle"] = json!(now.shuffle);
        state["repeatMode"] = json!(now.repeat);
    }
    state
}
fn playback(sm: &mut Smtc, cmd: &str, data: &Value) {
    let seq = data["seq"].as_u64().unwrap_or_default();
    if cmd == "pause" || (cmd == "toggle" && data["play"] != true) {
        crate::radio::cancel_start();
    }
    if crate::radio::needs_audio(cmd) {
        let radio = crate::radio::read();
        if !radio.can_play() {
            // The closed phone has no current playback snapshot. A toggle may
            // still stop a live session, but must never start desktop output.
            if cmd == "toggle" && data["play"] != true && sm.pause_if_playing() == Some(true) {
                deliver(seq, json!({"ok":true}));
                return;
            }
            if cmd == "toggle" && data["play"] != false && radio.can_wake()
                && crate::radio::radio_play(sm.player) {
                deliver(seq, json!({"ok":true, "startingRadio":true}));
                return;
            }
            deliver(seq, json!({"msg":radio.hint(),"ok":false}));
            return;
        }
    }
    let accepted = match cmd {
        // Honor the visible control even if the session changed after polling.
        // Closed-phone shortcuts deliberately omit play and use the live toggle.
        "toggle" => match data["play"].as_bool() {
            Some(true) => sm.play(),
            Some(false) => sm.pause(),
            None => sm.toggle(),
        },
        "pause" => sm.pause(),
        "next" => sm.next_track(),
        "prev" => sm.prev(),
        "seek" => data["value"]
            .as_i64()
            .filter(|ms| *ms >= 0)
            .and_then(|ms| sm.seek(ms)),
        _ => return,
    };
    if accepted == Some(true) {
        deliver(seq, json!({"ok":true}));
    } else {
        deliver(
            seq,
            json!({"msg":"Команда недоступна","ok":false}),
        );
    }
}

pub fn worker(rx: Receiver<String>) {
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    let win = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
    run(rx);
    if win {
        unsafe { RoUninitialize() }
    }
}
fn run(rx: Receiver<String>) {
    // VISE may start before VODKA has initialized the native mod.
    while !crate::radio::read().enabled() {
        if matches!(
            rx.recv_timeout(Duration::from_millis(250)),
            Err(RecvTimeoutError::Disconnected)
        ) {
            return;
        }
    }
    let mut player = crate::radio::read().player();
    let mut media_controls = Smtc::for_player(player);
    let (sample_media, sampled, media_task) = media_reader();
    let (volume, levels, volume_task) = crate::volume::spawn();
    let _input = InputWorker::spawn();
    let mut next_history = Instant::now() + Duration::from_secs(8);
    let mut tuning: Option<(u64, Instant)> = None;
    let mut selecting: Option<(Player, Instant)> = None;
    loop {
        if let Some((requested, until)) = selecting {
            let radio = crate::radio::read();
            if !radio.switching() || Instant::now() >= until {
                selecting = None;
                player = radio.player();
                media_controls = Smtc::for_player(player);
                announce(player != requested);
                let _ = sample_media.try_send((crate::radio::epoch(),MediaRequest::Poll(player)));
            }
        } else if crate::radio::read().player() != player {
            // A delayed desktop call may finish after the phone's timeout.
            player = crate::radio::read().player();
            media_controls = Smtc::for_player(player);
            announce(false);
        }
        for crate::volume::Sample(source, seq, level, native, epoch) in levels.try_iter() {
            if selecting.is_none() && player == source && crate::radio::current(player, epoch) {
                deliver(seq, json!({"volumeSample":true,"clientVolume":level,"nativeVolume":native}));
            }
        }
        for (epoch,source, seq, reply) in sampled.try_iter() {
            if selecting.is_none() && player == source && crate::radio::current(player, epoch) {
                deliver(seq, reply);
            }
        }
        if let Some((seq, deadline)) = tuning {
            let radio = crate::radio::read();
            if radio.player_selected() {
                if radio.direct() {
                    crate::radio::select_direct(false);
                }
                deliver(seq, json!({"tuneFinished":true,"outputDirect":false}));
                tuning = None;
            } else if Instant::now() >= deadline {
                deliver(seq, json!({"tuneFinished":true,"ok":false,
                    "msg":"Выберите Carbon VI в колесе радио"}));
                tuning = None;
            }
        }
        if selecting.is_none() && Instant::now() >= next_history {
            next_history = Instant::now() + Duration::from_secs(8);
            let r = crate::radio::read();
            if r.direct() || r.routed() {
                let _ = sample_media.try_send((crate::radio::epoch(),MediaRequest::History(player)));
            }
        }
        let raw = match rx.recv_timeout(Duration::from_millis(24)) {
            Ok(v) => v,
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => continue,
        };
        let Ok(c) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if c["cmd"] == "bindings" {
            crate::input::set_bindings(&c["keys"]);
            continue;
        }
        if c["cmd"] == "open_phone" {
            if crate::radio::read().enabled() {
                crate::input::open_phone();
            }
            continue;
        }
        if c["cmd"] == "hello" {
            if selecting.is_none() {
                let current = crate::radio::read().player();
                if current != player {
                    player = current;
                    media_controls = Smtc::for_player(player);
                }
                announce(false);
            }
            continue;
        }
        if selecting.is_none() && c["service"] == player.name() && crate::radio::read().enabled() {
            if c["cmd"]=="state" { next_history=Instant::now()+Duration::from_secs(8); }
            if matches!(c["cmd"].as_str(), Some("state" | "volume_read" | "volume")) {
                let seq = c["seq"].as_u64().unwrap_or_default();
                let change = if c["cmd"] == "volume" {
                    c["value"].as_u64().map(|v| v.min(100) as u32)
                } else { None };
                let _ = volume.send(crate::volume::Request(player, seq, change, crate::radio::epoch()));
                if c["cmd"] != "state" { continue; }
            }
            if c["cmd"] == "preferences" {
                crate::smtc::SCREEN.store(c["screen"] == true, std::sync::atomic::Ordering::Release);
                if let Some(mask) = c["autoplay"].as_u64() { crate::radio::autoplay(mask as u32); }
            } else if c["cmd"] == "detect" {
                if crate::radio::read().duo() {
                    if let Some(active) = media_controls.only_playing() {
                        deliver(0, json!({"detected":active.name()}));
                    }
                }
            } else if c["cmd"] == "favorite" {
                let seq = c["seq"].as_u64().unwrap_or_default();
                let req = MediaRequest::Favorite(player, seq, c["title"].as_str().unwrap_or("").into(),
                    c["artist"].as_str().unwrap_or("").into(), Instant::now());
                if sample_media.try_send((crate::radio::epoch(),req)).is_err() {
                    deliver(seq,json!({"favoriteResult":true,"ok":false,"status":"busy"}));
                }
            } else if c["cmd"] == "select_player" {
                let Some(next) = c["value"].as_str().and_then(Player::parse) else {
                    announce(true);
                    continue;
                };
                if next == player {
                    announce(false);
                } else if crate::radio::select_player(next) {
                    tuning = None;
                    selecting = Some((next, Instant::now() + Duration::from_secs(7)));
                } else {
                    announce(true);
                }
            } else if c["cmd"] == "tune_radio" {
                let seq = c["seq"].as_u64().unwrap_or_default();
                if crate::radio::read().station_available() {
                    tuning = Some((seq, Instant::now() + Duration::from_secs(4)));
                    deliver(seq, json!({"tuneRadio":true}));
                } else {
                    deliver(seq, json!({"tuneFinished":true,"ok":false,"msg":"Радио ещё не готово"}));
                }
            } else if c["cmd"] == "direct_output" {
                tuning = None;
                let seq = c["seq"].as_u64().unwrap_or_default();
                let direct = c["value"] == true;
                let radio = crate::radio::read();
                if !direct && radio.direct() && !radio.player_selected() && c["unload"] != true {
                    media_controls.pause();
                }
                if crate::radio::select_direct(direct) {
                    crate::radio::cancel_start();
                    deliver(seq, json!({"outputDirect":direct}));
                } else {
                    deliver(seq, json!({"outputDirect":false,"msg":"Обновите мод Carbon VI"}));
                }
            } else if matches!(c["cmd"].as_str(), Some("shuffle" | "repeat")) {
                let seq = c["seq"].as_u64().unwrap_or_default();
                let mode = if c["cmd"] == "shuffle" {
                    Mode::Shuffle
                } else {
                    Mode::Repeat
                };
                if sample_media
                    .try_send((crate::radio::epoch(), MediaRequest::Mode(player, seq, mode)))
                    .is_err()
                {
                    deliver(
                        seq,
                        json!({"ok":false,"msg":"Плеер занят"}),
                    );
                }
            } else {
                if let Some(cmd) = c["cmd"].as_str().filter(|cmd| *cmd != "state") {
                    playback(&mut media_controls, cmd, &c);
                }
                let _ = sample_media.try_send((crate::radio::epoch(),MediaRequest::Poll(player)));
            }
        }
    }
    drop(volume);
    drop(levels);
    drop(sampled);
    drop(sample_media);
    if crate::radio::read().direct() {
        crate::radio::select_direct(false);
    }
    let _ = media_task.join();
    let _ = volume_task.join();
}
