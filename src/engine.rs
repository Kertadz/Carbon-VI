use crate::{
    client::{Client, Mode},
    input::Worker as InputWorker,
    smtc::{Now, Smtc},
};
use serde_json::{json, Value};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

const NAME: &str = "spotify";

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
    }
    v["service"] = json!(NAME);
    v["seq"] = json!(seq);
    let s = v.to_string();
    if s.len() <= 32768 {
        crate::emit("carbon:reply", &s)
    }
}
enum MediaRequest {
    Poll,
    Mode(u64, Mode),
}

fn media_reader() -> (
    mpsc::SyncSender<MediaRequest>,
    Receiver<(u64, Value)>,
    std::thread::JoinHandle<()>,
) {
    let (request, work) = mpsc::sync_channel(1);
    let (result, snapshots) = mpsc::channel();
    let task = std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
        let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        let mut sm = Smtc::default();
        let client = Client::new();
        while let Ok(request) = work.recv() {
            let reply = match request {
                MediaRequest::Poll => {
                    let sampled = Instant::now();
                    let now = sm.now().map(|n| (sampled, n));
                    let mut data = state(now.as_ref());
                    if let Some(client) = client.as_ref().filter(|_| data["desktop"] == true) {
                        if data["shuffle"].is_null() {
                            data["shuffle"] =
                                json!(client.mode(Mode::Shuffle).map(|value| value != 0));
                        }
                        if data["repeatMode"].is_null() {
                            data["repeatMode"] = json!(client.mode(Mode::Repeat));
                        }
                    }
                    (0, data)
                }
                MediaRequest::Mode(seq, mode) => {
                    let ok = client.as_ref().is_some_and(|client| client.toggle(mode))
                        || match mode {
                            Mode::Shuffle => sm.toggle_shuffle(),
                            Mode::Repeat => sm.cycle_repeat(),
                        } == Some(true);
                    (
                        seq,
                        if ok {
                            json!({"ok":true})
                        } else {
                            json!({"ok":false,"msg":"Команда недоступна в Spotify"})
                        },
                    )
                }
            };
            if result.send(reply).is_err() {
                break;
            }
        }
        drop(sm);
        drop(client);
        if init {
            unsafe { RoUninitialize() }
        }
    });
    (request, snapshots, task)
}

fn state(media: Option<&(Instant, Now)>) -> Value {
    let recent = media.filter(|(t, _)| t.elapsed() < Duration::from_secs(3));
    let desktop = recent.is_some() || !crate::smtc::spotify_windows().is_empty();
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
    if crate::radio::needs_audio(cmd) {
        let radio = crate::radio::read();
        if !radio.can_play() {
            deliver(seq, json!({"msg":radio.hint(),"ok":false}));
            return;
        }
    }
    let accepted = match cmd {
        "toggle" => sm.toggle(),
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
            json!({"msg":"Команда недоступна в Spotify","ok":false}),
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
    let mut media_controls = Smtc::default();
    let (sample_media, sampled, media_task) = media_reader();
    let _input = InputWorker::spawn();
    let mut tuning: Option<(u64, Instant)> = None;
    loop {
        for (seq, reply) in sampled.try_iter() {
            deliver(seq, reply);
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
        let raw = match rx.recv_timeout(Duration::from_millis(12)) {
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
            let enabled = if crate::radio::read().enabled() {
                vec![NAME]
            } else {
                Vec::new()
            };
            crate::emit(
                "carbon:reply",
                &json!({"services":enabled,"selected":NAME, "language": system_language()})
                    .to_string(),
            );
            continue;
        }
        if c["service"] == NAME && crate::radio::read().enabled() {
            if c["cmd"] == "volume" {
                if let Some(v) = c["value"].as_u64() {
                    crate::radio::set_volume(v.min(100) as u32);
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
                    let mut reply = json!({"outputDirect":direct});
                    if direct && !radio.direct() && media_controls.play() != Some(true) {
                        reply["msg"] = json!("Запустите плеер на ПК");
                    }
                    deliver(seq, reply);
                } else {
                    deliver(seq, json!({"outputDirect":false,"msg":"Обновите Carbon VI в VODKA"}));
                }
            } else if matches!(c["cmd"].as_str(), Some("shuffle" | "repeat")) {
                let seq = c["seq"].as_u64().unwrap_or_default();
                let mode = if c["cmd"] == "shuffle" {
                    Mode::Shuffle
                } else {
                    Mode::Repeat
                };
                if sample_media
                    .try_send(MediaRequest::Mode(seq, mode))
                    .is_err()
                {
                    deliver(
                        seq,
                        json!({"ok":false,"msg":"Spotify занят, попробуй ещё раз"}),
                    );
                }
            } else {
                if let Some(cmd) = c["cmd"].as_str().filter(|cmd| *cmd != "state") {
                    playback(&mut media_controls, cmd, &c);
                }
                let _ = sample_media.try_send(MediaRequest::Poll);
            }
        }
    }
    drop(sampled);
    drop(sample_media);
    if crate::radio::read().direct() {
        crate::radio::select_direct(false);
    }
    let _ = media_task.join();
}
