//! Desktop media control follows the player's powered station. Other
//! receivers only count when world_radios is explicitly enabled.
//! - Spotify desktop through the Windows media session API (GlobalSystemMediaTransportControls, the same API
//!   tools/spotify_ctl.py uses; no Spotify keys): plays while our station is on, pauses when the player leaves it
//!   (only if it was playing for us), and puts each new title/artists into the wheel's song text (songs::set_song);
//!   its play state also gates the in-car dancing (dance::MUSIC);
//! - item 3 (inject.rs): while our station plays and the wave player hook is in, Spotify's own output is lowered to
//!   -80 dB and its captured audio goes through the game. Leaving the station, Spotify keeps playing (lowered) for
//!   GRACE, so a short gap (the game briefly not playing it, scrolling away and back on the wheel) is bridged and
//!   coming back is instant; then it is paused and its volume put back. The game state is checked every 50 ms.
//! Unload: tools/inject.py calls vi_link_stop first, which waits until the thread has fully exited; DLL code must not
//! be running on any thread when FreeLibrary unmaps it.
use crate::game::*;
use crate::{log, songs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::WaitForSingleObject;

static STOP: AtomicBool = AtomicBool::new(false);
/// After the player leaves our station Spotify plays on (lowered, inaudible) this long before it is paused. Short: the
/// song moves on unheard meanwhile (30 s skipped half a minute of a song each time the wheel passed the station).
const GRACE: Duration = Duration::from_millis(350);
/// Keep desktop audio low during a slow or rejected pause, but always release the mixer.
const PAUSE_RETRY: Duration = Duration::from_secs(3);

#[derive(Default)]
struct RadioPlayback {
    owned: bool,
    left_at: Option<Instant>,
    pause_requested: Option<Instant>,
    next_pause: Option<Instant>,
    play_pending: Option<Instant>,
}

#[derive(Debug, PartialEq, Eq)]
enum RadioExit { Idle, Grace, Pause }

impl RadioPlayback {
    fn started(&mut self, now: Instant) {
        self.owned = true;
        // Windows can acknowledge Play before the session reports Playing.
        self.play_pending = Some(now + Duration::from_millis(1500));
    }

    fn observe(&mut self, routed: bool, playing: bool) {
        if playing { self.play_pending = None; }
        if routed {
            self.owned = playing || self.play_pending.is_some_and(|until| Instant::now() < until);
        }
    }

    fn pause_due(&mut self, playing: bool, now: Instant) -> bool {
        if !playing {
            if !self.play_pending.is_some_and(|until| now < until) {
                self.owned = false;
                log("audio: left station, pause confirmed");
            }
            return false;
        }
        if self.next_pause.is_some_and(|next| now < next) { return false; }
        self.next_pause = Some(now + Duration::from_millis(500));
        true
    }

    fn leaving(&mut self, want: bool, direct: bool, now: Instant) -> RadioExit {
        if direct {
            *self = Self::default();
        }
        if want || !self.owned {
            self.left_at = None;
            self.pause_requested = None;
            self.next_pause = None;
            return RadioExit::Idle;
        }
        if now.duration_since(*self.left_at.get_or_insert(now)) < GRACE {
            return RadioExit::Grace;
        }
        if now.duration_since(*self.pause_requested.get_or_insert(now)) >= PAUSE_RETRY {
            log("audio: pause not confirmed within 3 seconds, releasing mixer");
            self.owned = false;
            return RadioExit::Idle;
        }
        RadioExit::Pause
    }
}
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn start() {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    if t.is_some() { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio link".into()).spawn(run) {
        Ok(h) => { *t = Some(h); log("link: thread started"); }
        Err(e) => log(&format!("link: thread spawn failed: {e}")),
    }
}

/// spotify_phone patch: true while the game plays the Spotify station (own radio or headphones) and its audio goes
/// through the game (Spotify lowered on the PC).
static ROUTED: AtomicBool = AtomicBool::new(false);
static TUNED: AtomicBool = AtomicBool::new(false);
static PLAYER_SELECTED: AtomicBool = AtomicBool::new(false);
pub fn tuned()->bool{TUNED.load(Ordering::Acquire)}
pub fn player_selected() -> bool { PLAYER_SELECTED.load(Ordering::Acquire) }
pub fn routed()->bool{ROUTED.load(Ordering::Acquire)}
// Bind each manual Play to this station and player. A paused app may
// publish metadata long before it creates its first WASAPI session.
static MANUAL_PLAY: Mutex<Option<(u32, Instant)>> = Mutex::new(None);

#[cfg(not(feature = "light"))]
#[no_mangle]
pub extern "system" fn carbon_vi_radio_play(player: u32) -> u32 {
    let source = crate::carbon::generation();
    if source & 1 != player || !player_selected() || crate::carbon::direct() { return 0; }
    let Ok(mut pending) = MANUAL_PLAY.lock() else { return 0 };
    *pending = Some((source, Instant::now()));
    1
}

fn valid_play(request: Option<(u32, Instant)>, source: u32, selected: bool, now: Instant) -> bool {
    selected && request.is_some_and(|(id, sent)| id == source && now.duration_since(sent) < Duration::from_secs(2))
}

#[test]
fn pending_play_expires_and_cannot_follow_a_player_switch_or_exit() {
    let now = Instant::now();
    let request = Some((4, now));
    assert!(valid_play(request, 4, true, now));
    assert!(!valid_play(request, 6, true, now));
    assert!(!valid_play(request, 4, false, now));
    assert!(!valid_play(request, 4, true, now + Duration::from_secs(2)));
}

/// One start request per tune-in. A rejected request may be retried, but
/// accepted playback and manual pauses never trigger a second request.
#[derive(Default)]
struct RadioStart {
    remaining: u8,
    next: Option<Instant>,
    resume_until: Option<Instant>,
    pause_in_flight: Option<Instant>,
}

impl RadioStart {
    fn tune(&mut self, want: bool, was: bool) {
        if !want || !was {
            self.remaining = if want { 3 } else { 0 };
            self.next = None;
            self.resume_until = None;
        }
    }

    // Only re-arm if the mod paused active playback for a lost route.
    // A late recovery must not start the app minutes later.
    fn recover(&mut self, now: Instant) {
        self.remaining = 2;
        self.next = None;
        self.resume_until = Some(now + Duration::from_secs(12));
    }

    fn pause_sent(&mut self, now: Instant) {
        self.pause_in_flight = Some(now + Duration::from_millis(900));
    }

    fn due(&mut self, ready: bool, status: Status, now: Instant) -> bool {
        // Rapid retune: the player can still report Playing for a few
        // polls after accepting Pause. Don't consume the new start yet.
        if let Some(until) = self.pause_in_flight {
            if now < until && matches!(status, Status::Playing | Status::Changing) {
                return false;
            }
            self.pause_in_flight = None;
        }
        if self.resume_until.is_some_and(|until| now >= until)
            || (status == Status::Playing && (ready || self.resume_until.is_none())) {
            self.accepted();
        }
        if !ready || self.remaining == 0 || self.next.is_some_and(|t| now < t)
            || matches!(status, Status::Changing | Status::Closed) {
            return false;
        }
        self.remaining -= 1;
        self.next = Some(now + Duration::from_millis(650));
        true
    }

    fn accepted(&mut self) {
        self.remaining = 0;
        self.resume_until = None;
        self.pause_in_flight = None;
    }
}

/// spotify_phone patch: 1 while Spotify is heard through the game only, else 0. Read by spotify_phone.asi.
#[no_mangle]
pub unsafe extern "system" fn vi_spotify_routed(_: *const u64) -> u32 {
    ROUTED.load(Ordering::Relaxed) as u32
}

/// Stop the DLL's threads before an unload: the start-up thread (it may still be waiting for the game, see
/// lib.rs wait_ready), the beat thread (beat.rs) and the link thread; waits up to 10 s / 5 s. 0 = both gone, 1 = something still runs (do not
/// unload then).
#[no_mangle]
pub unsafe extern "system" fn vi_link_stop(_: *const u64) -> u32 {
    crate::QUIT.store(true, Ordering::SeqCst);
    let t0 = Instant::now();
    while crate::RUNNING.load(Ordering::SeqCst) {
        if t0.elapsed() > Duration::from_secs(10) { log("link: start-up thread did not stop within 10 s"); return 1; }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(100)); // its last instructions after clearing RUNNING
    if !crate::files::stop() { return 1; }
    if !crate::pad::stop() { return 1; }
    if !crate::beat::stop() { return 1; }
    STOP.store(true, Ordering::SeqCst);
    // the link thread stops pad + files again on its way out (it may have started them); one that timed out there is
    // handed back and still runs: then no unload. Checked after the link thread is gone, here and on a retry
    let children = || if crate::pad::stop() && crate::files::stop() { 0 } else { 1 };
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return 1 };
    let Some(h) = h else { return children() };
    use std::os::windows::io::AsRawHandle;
    if WaitForSingleObject(h.as_raw_handle() as _, 5000) != WAIT_OBJECT_0 {
        log("link: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return 1;
    }
    let _ = h.join();
    log("link: thread stopped");
    children()
}

/// DllMain detach: by now the thread must be gone (inject.py unload calls vi_link_stop first).
pub fn on_detach() {
    STOP.store(true, Ordering::SeqCst);
    if let Ok(t) = THREAD.try_lock() {
        if t.is_some() { log("link: WARNING: unloading while the link thread runs (vi_link_stop was not called)"); }
    }
}

fn status_name(s: Status) -> &'static str {
    match s.0 { 0 => "closed", 1 => "opened", 2 => "changing", 3 => "stopped", 4 => "playing", 5 => "paused", _ => "?" }
}

static CANCEL_START: AtomicBool = AtomicBool::new(false);
#[no_mangle]
pub extern "system" fn carbon_vi_cancel_start() {
    CANCEL_START.store(true, Ordering::Release);
    if let Ok(mut request) = MANUAL_PLAY.lock() { *request = None; }
}

#[derive(Default)]
struct StartupBudget(u64);
impl StartupBudget {
    fn timeout(&self) -> Duration {
        Duration::from_millis(if self.0 == 0 { 1250 } else { (self.0 * 2 + 300).clamp(850, 2200) })
    }
    fn observe(&mut self, elapsed: Duration) {
        self.0 = elapsed.as_millis().clamp(1, 2200) as u64;
    }
}
#[test]
fn startup_budget_adapts_within_limits() {
    let mut budget = StartupBudget::default();
    for (sample, expected) in [(50,850),(650,1600),(2300,2200)] {
        budget.observe(Duration::from_millis(sample));
        assert_eq!(budget.timeout(), Duration::from_millis(expected));
    }
}

struct Link {
    follow: bool,
    manual_until: Option<Instant>,
    budget: StartupBudget,
    metadata_due: Option<Instant>,
    reconnect_since: Option<Instant>,
    vol: crate::inject::SpotifyVolume,
    last_stats: Instant,
    playback: RadioPlayback,
    start: RadioStart,
    last_want: bool,
    last_direct: bool,
    last_playing: bool,
    mgr: Option<Manager>,
    next_mgr_try: Instant,
    last_state: String,
    last_song: (String, String),
    last_err: String,
    // all the song's artists (artists.rs, Spotify's accessibility tree; the media session has the first one only)
    artists: crate::artists::Artists,
    raw: (String, String, String, i32), // the media session's title + artist + album + track number the list below belongs to
    all: Option<Vec<String>>,
    read_since: Option<Instant>,    // asking since then (the song changed); None: found or given up (read_wait)
    next_read: Instant,
    last_early: u32,
    last_carrier: u32,
    last_sid: u32,
    loud: crate::loud::Loud,        // local files at the loudness of streamed songs
    local: Option<bool>,            // the song is a local file (None: not known yet)
    local_until: Option<Instant>,   // look for a local file's bar until then
    art: crate::art::Art,           // the album cover as the wheel icon (CarbonVI.toml album_art, default off)
    diag: crate::diag::Diag,        // issue #11's diagnostics (logging only)
}

/// How long a song with no track number is looked for in Spotify's bar as a local file.
const LOCAL_LOOK: Duration = Duration::from_secs(30);

/// Asking Spotify's page again after a miss (a bar check is < 1 ms; artists.rs limits full searches to one a second).
const READ_EVERY: Duration = Duration::from_millis(250);
/// Spotify's page usually shows a new song within a second, but it can lag far longer (seen 2026-12-12 under VODKA:
/// more than 6 s after a run of quick skips, while the game was in front): after the first seconds, ask less often
/// (each full search can take up to artists.rs's 1.5 s timeout on this thread), and give up after two minutes.
const READ_FAST_FOR: Duration = Duration::from_secs(6);
const READ_SLOW_EVERY: Duration = Duration::from_secs(5);
const READ_GIVE_UP: Duration = Duration::from_secs(120);

/// `age` after the song changed: ask now, and again after the returned wait if it misses; None = stop asking.
fn read_wait(age: Duration) -> Option<Duration> {
    if age >= READ_GIVE_UP { None } else if age < READ_FAST_FOR { Some(READ_EVERY) } else { Some(READ_SLOW_EVERY) }
}

impl Link {
    fn read_due(&self) -> bool { self.read_since.is_some() && Instant::now() >= self.next_read }
}

#[test]
fn radio_pauses_preexisting_playback_before_restoring_desktop_volume() {
    let mut playback = RadioPlayback::default();
    let now = Instant::now();
    playback.observe(false, true);
    assert_eq!(playback.leaving(false, false, now), RadioExit::Idle);
    playback.observe(true, true);
    assert_eq!(playback.leaving(false, false, now), RadioExit::Grace);
    assert_eq!(playback.leaving(false, false, now + GRACE), RadioExit::Pause);
    assert_eq!(playback.leaving(false, false, now + GRACE + PAUSE_RETRY), RadioExit::Idle);
}

#[test]
fn retuning_or_selecting_direct_cancels_a_pending_pause() {
    let mut playback = RadioPlayback::default();
    let now = Instant::now();
    playback.observe(true, true);
    assert_eq!(playback.leaving(false, false, now), RadioExit::Grace);
    assert_eq!(playback.leaving(true, false, now + GRACE), RadioExit::Idle);
    assert_eq!(playback.leaving(false, false, now + GRACE), RadioExit::Grace);
    assert_eq!(playback.leaving(false, true, now + GRACE * 2), RadioExit::Idle);
    assert_eq!(playback.leaving(false, false, now + GRACE * 3), RadioExit::Idle);
}

#[test]
fn carbon_phone_pause_survives_polling() {
    let now = Instant::now();
    let mut start = RadioStart::default();
    start.tune(true, false);
    assert!(!start.due(false, Status::Paused, now));
    assert!(!start.due(true, Status::Changing, now));
    assert!(start.due(true, Status::Paused, now));
    assert!(!start.due(true, Status::Paused, now));
    assert!(start.due(true, Status::Paused, now + Duration::from_secs(1)));
    start.accepted();
    start.tune(true, true);
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(3)));
}

#[test]
fn rapid_return_waits_for_an_outstanding_pause_but_not_a_later_manual_pause() {
    let now = Instant::now();
    let mut start = RadioStart::default();
    start.pause_sent(now);
    start.tune(false, false);
    start.tune(true, false);
    assert!(!start.due(true, Status::Playing, now + Duration::from_millis(100)));
    assert!(start.due(true, Status::Paused, now + Duration::from_millis(300)));
    start.accepted();
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(1)));
    start.pause_sent(now);
    start.tune(true, false);
    assert!(!start.due(true, Status::Playing, now + Duration::from_secs(1)));
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(2)));
}

#[test]
fn resume_after_capture_failure_expires_and_obeys_cancel() {
    let now = Instant::now();
    let mut start = RadioStart::default();
    start.recover(now);
    assert!(!start.due(false, Status::Playing, now));
    assert!(start.due(true, Status::Paused, now + Duration::from_secs(2)));
    start.accepted();
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(3)));
    start.recover(now);
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(13)));
    start.recover(now);
    start.tune(false, true);
    assert!(!start.due(true, Status::Paused, now));
}

#[test]
fn rejected_starts_are_bounded_and_cancelled_on_exit() {
    let mut start = RadioStart::default();
    let now = Instant::now();
    start.tune(true, false);
    for n in 0..5 {
        assert_eq!(start.due(true, Status::Stopped, now + Duration::from_secs(n)), n < 3);
    }
    start.tune(true, false);
    assert!(!start.due(true, Status::Playing, now));
    assert!(!start.due(true, Status::Paused, now));
    start.tune(true, false);
    start.tune(false, true);
    assert!(!start.due(true, Status::Paused, now));
}
fn run() {
    // Core Audio (inject.rs, Spotify's session volume) needs COM on this thread; WinRT works in the same MTA
    let com = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
    if let Err(error) = com.ok() {
        log(&format!("link: COM initialization failed: {error}"));
        return;
    }
    run_radio();
    unsafe { windows::Win32::System::Com::CoUninitialize(); }
}

fn run_radio() {
    let toml = std::fs::read_to_string(crate::data_dir().join(crate::CONFIG)).unwrap_or_default();
    let lufs = toml_num(&toml, "local_files_lufs").filter(|v| (-30.0..=-5.0).contains(v)).unwrap_or(-14.0);
    let loud = crate::loud::Loud::new(false, lufs);
    let mut l = Link { follow: cfg!(feature = "light-duo") && crate::carbon::DUO && toml_bool(&toml,"auto_player").unwrap_or(true),
                       manual_until: None, budget: StartupBudget::default(), metadata_due: None, reconnect_since: None, vol: crate::inject::SpotifyVolume::new(), last_stats: Instant::now(), playback: RadioPlayback::default(), start: RadioStart::default(), last_want: false, last_direct: false,
                       last_playing: false, mgr: None, next_mgr_try: Instant::now(), last_state: String::new(),
                       last_song: (String::new(), String::new()), last_err: String::new(),
                       artists: crate::artists::Artists::new(), raw: (String::new(), String::new(), String::new(), -2), all: None, read_since: None,
                       next_read: Instant::now(), last_early: 0,
                       last_carrier: f32::NAN.to_bits(), last_sid: 0x10000,
                       loud, local: None, local_until: None,
                       art: crate::art::Art::new(toml_bool(&toml, "album_art").unwrap_or(true)), diag: crate::diag::Diag::new() };
    if l.loud.is_on() { crate::files::start(l.loud.file_keys()); } // local files measured before they play
    let controller = !cfg!(feature = "light") || toml_bool(&toml, "controller_skip").unwrap_or(true);
    let keyboard = cfg!(feature = "light") && toml_bool(&toml, "hotkeys").unwrap_or(true);
    if controller || keyboard { crate::pad::start(controller, keyboard); }
    let diagnostics = !cfg!(feature = "light") && toml_bool(&toml,"diagnostics") == Some(true);
    let world = !cfg!(feature = "light") && toml_bool(&toml, "world_radios").unwrap_or(false);
    WORLD_RADIOS.store(world, Ordering::Relaxed);
    if cfg!(feature = "light") {
        let db = light_gain_db(&toml);
        crate::inject::set_light_gain(db);
        log(&format!("Carbon VI Light: station controls ready, radio gain {db:+.1} dB"));
    } else {
        log(if world { "link: world radios enabled" } else { "link: player's own radio only" });
    }
    while !STOP.load(Ordering::SeqCst) {
        if cfg!(feature = "light-duo") && crate::carbon::DUO && crate::pad::change_player() {
            l.manual_until = Some(Instant::now() + Duration::from_secs(30));
            l.switch_player(other_player(crate::carbon::player()));
        }
        if let Some((source, sent)) = crate::carbon::switch_request() {
            if sent.elapsed() < Duration::from_secs(5) && source != crate::carbon::player() {
                l.switch_player(source);
            }
            crate::carbon::finish_switch();
        }
        if let Err(e) = l.tick() {
            let s = format!("{e}");
            if s != l.last_err { log(&format!("link: media session error: {s}")); l.last_err = s; }
            l.mgr = None; // ask for the manager again
        }
        // issue #11's diagnostics: after the tick, so a slow look into Spotify never holds up its controls
        if diagnostics { l.diag.tick(&mut l.artists); }
        // next full tick in 0.25 s (a new song is seen within that), or at once when the player tunes to / away from our
        // station, when a new song's artists are due to be asked for again, or when its cover is due to be read
        for _ in 0..5 {
            if STOP.load(Ordering::SeqCst) { break; }
            std::thread::sleep(Duration::from_millis(50));
            if (l.playback.left_at.is_some() && l.playback.pause_requested.is_none())
                || (l.last_want && !routed() && crate::beat::available() && l.start.remaining > 0)
                || MANUAL_PLAY.lock().is_ok_and(|r| r.is_some()) || crate::carbon::direct() != l.last_direct
                || (!l.last_direct && want_now() != l.last_want)
                || ((l.last_want || l.last_direct) && (l.read_due() || l.art.due())) { break; }
        }
    }
    TUNED.store(false, Ordering::Release);
    PLAYER_SELECTED.store(false, Ordering::Release);
    ROUTED.store(false, Ordering::Release);
    // Pause the radio session before restoring its desktop volume on unload.
    if l.playback.owned && !crate::carbon::direct() && crate::inject::installed() {
        if let Err(e) = l.pause_spotify() { log(&format!("link: pause on exit failed: {e}")); }
    }
    // vi_link_stop stopped these before this thread, but this thread may have started them after that (its own
    // start-up above, still running when the unload came); vi_link_stop waits for this thread, so for them too
    crate::pad::stop();
    crate::files::stop();
    l.loud.file_measured(crate::files::take_done()); // the scan stopped before this thread (vi_link_stop)
    l.loud.finish();
    l.mgr = None;
    l.vol.shutdown();
    drop(l);
}

/// The game ran wave players of our station this long ago at most: some receiver is playing it.
const GAME_PLAYS_WINDOW_MS: u64 = 600;
static HITS_SEEN: AtomicU64 = AtomicU64::new(0);
static HITS_AT_MS: AtomicU64 = AtomicU64::new(0); // 0 = never
static GAME_PLAYS: AtomicBool = AtomicBool::new(false);
/// CarbonVI.toml `world_radios` (default false): the game playing our station anywhere counts too, not only the
/// player's own radio. Off, a radio elsewhere (a shop, another car) plays silence: Spotify does not run on unheard for
/// it (a mission's 21 s of such plays, each 38 s or more after the player's car had stopped playing the station, moved a
/// song on by 36 s, 2026-12-12).
static WORLD_RADIOS: AtomicBool = AtomicBool::new(false);

fn uptime_ms() -> u64 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// The game is running wave players of our station (inject.rs counts one hit for each, every mixer tick), so some
/// receiver is playing it: the player's car radio, the headphones or a world radio, wherever the player is. The game
/// creates the station's streams only for a receiver that is tuned to it, powered and within hearing, and the count
/// stood still while nothing played it (vi_radio.log of a session that tuned away: the same hits 45 s apart). The
/// radio object's current station (+0xF60) is only the player's own radio: a world radio never sets it. Called from the
/// link thread only.
fn game_plays_us() -> bool {
    let hits = crate::inject::HITS.load(Ordering::Relaxed);
    let now = uptime_ms();
    if HITS_SEEN.swap(hits, Ordering::Relaxed) != hits { HITS_AT_MS.store(now, Ordering::Relaxed); }
    let at = HITS_AT_MS.load(Ordering::Relaxed);
    let plays = at != 0 && now - at < GAME_PLAYS_WINDOW_MS;
    if GAME_PLAYS.swap(plays, Ordering::Relaxed) != plays {
        log(&format!("link: the game {} our station (wave player hits {hits})", if plays { "plays" } else { "stopped playing" }));
    }
    plays
}

fn want_now() -> bool {
    update_station().wanted()
}

struct Station {
    powered: bool,
    selected: bool,
    audible: bool,
}

impl Station {
    fn wanted(&self) -> bool {
        wants_station(self.selected, self.audible, WORLD_RADIOS.load(Ordering::Relaxed))
    }
}

// An abandoned car can keep producing audio for minutes.
fn wants_station(selected: bool, audible: bool, world: bool) -> bool {
    selected || (world && audible)
}

fn update_station() -> Station {
    let image = crate::image_base();
    let radio = if image != 0 { radio_object(image) } else { 0 };
    let clone = crate::setup::CLONE.load(Ordering::Relaxed);
    let (current, powered) = if radio != 0 {
        (unsafe { player_station(image, radio) }, radio_on(radio))
    } else {
        (0, false)
    };
    let selected = clone != 0 && current == clone && powered;
    let audible = clone != 0 && game_plays_us();
    Station { powered, selected, audible }
}

fn other_player(player: crate::player::Player) -> crate::player::Player {
    use crate::player::Player::*;
    match player { Spotify => Yandex, Yandex => Spotify }
}

// The current service wins ties. A paused alternative is only a fallback
// when Windows no longer has any usable session for the current service.
fn follow_other(current: Option<Status>, other: Option<Status>, manual: bool) -> bool {
    if manual || matches!(current, Some(Status::Playing | Status::Changing)) { return false; }
    other == Some(Status::Playing) || (matches!(current, None | Some(Status::Closed))
        && matches!(other, Some(Status::Paused | Status::Opened | Status::Stopped)))
}

#[test]
fn duo_selection_respects_manual_choice_and_simultaneous_players() {
    assert!(!follow_other(Some(Status::Playing), Some(Status::Playing), false));
    assert!(!follow_other(Some(Status::Paused), Some(Status::Paused), false));
    assert!(!follow_other(Some(Status::Paused), Some(Status::Playing), true));
    assert!(follow_other(Some(Status::Paused), Some(Status::Playing), false));
    assert!(follow_other(None, Some(Status::Paused), false));
    assert!(!follow_other(None, None, false));
    assert!(!follow_other(Some(Status::Changing), Some(Status::Playing), false));
}

impl Link {
    fn switch_player(&mut self, source: crate::player::Player) {
        // Release the old session on its owning thread, before changing any PID filters.
        if (self.playback.owned || crate::carbon::direct()) && self.pause_spotify().is_err() {
            log("Could not pause previous player, keeping current service");
            return;
        }
        if !self.vol.release_player() { return; }
        ROUTED.store(false, Ordering::Release);
        self.start = RadioStart::default();
        self.budget = StartupBudget::default();
        self.metadata_due = None;
        self.reconnect_since = None;
        crate::inject::discard_radio();
        crate::carbon::activate(source);
        self.vol = crate::inject::SpotifyVolume::new();
        self.playback = RadioPlayback::default();
        self.last_want = false;
        self.last_playing = false;
        self.mgr = None;
        self.next_mgr_try = Instant::now();
        self.raw = Default::default();
        self.all = None;
        self.local = None;
        self.read_since = None;
        self.art.clear();
        self.publish_song("", "");
        if let Err(err) = std::fs::write(crate::data_dir().join(crate::carbon::PLAYER_FILE), source.name()) {
            log(&format!("Could not save music service: {err}"));
        }
        log(&format!("Carbon VI player: {}", source.name()));
    }

    /// Publish metadata before artwork or accessibility lookups can stall this tick; enrich artists later.
    fn publish_song(&mut self, title: &str, artist: &str) {
        let song = song_text(title, artist, self.all.as_deref());
        if song != self.last_song {
            unsafe { songs::set_song(&song.0, &song.1); }
            log(&format!("link: song text -> {} / {}{}", song.0, song.1, if self.all.is_some() { " (all artists)" } else { "" }));
            self.last_song = song;
        }
    }

    fn pause_spotify(&mut self) -> windows::core::Result<bool> {
        let mgr = match self.mgr.take() { Some(m) => m, None => Manager::RequestAsync()?.join()? };
        let sessions = mgr.GetSessions()?;
        for i in 0..sessions.Size()? {
            let s = sessions.GetAt(i)?;
            if s.SourceAppUserModelId().map(|id| crate::is_player_session(&id.to_string())).unwrap_or(false) {
                if s.GetPlaybackInfo()?.PlaybackStatus()? != Status::Playing { continue; }
                if !s.TryPauseAsync()?.join()? {
                    return Err(windows::core::Error::from(windows::core::HRESULT(0x80004005u32 as i32)));
                }
                self.playback.owned = false;
                log("link: previous player released");
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn state(&mut self, s: String) {
        if s != self.last_state { log(&format!("link: {s}")); self.last_state = s; }
    }

    fn tick(&mut self) -> windows::core::Result<()> {
        let station = update_station();
        let radio_want = station.wanted();
        let Station { powered: on, selected: by_radio, .. } = station;
        TUNED.store(radio_want, Ordering::Release);
        PLAYER_SELECTED.store(by_radio, Ordering::Release);
        let direct = crate::carbon::direct();
        let entering_direct = direct && !self.last_direct;
        let returning = !direct && self.last_direct;
        self.last_direct = direct;
        let want = radio_want && !direct;
        let inj = crate::inject::installed() && crate::beat::available();
        let leaving = self.playback.leaving(want, direct, Instant::now());
        let grace = leaving == RadioExit::Grace;
        let was_want = self.last_want;
        self.last_want = want;
        // Keep the saved attenuation through a short capture restart. Releasing
        // it immediately would leak the selected stream to desktop output.
        let reconnecting = if want && !inj && self.playback.owned {
            let since = self.reconnect_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= Duration::from_secs(4) {
                if let Ok(paused) = self.pause_spotify() {
                    self.playback.owned = false;
                    if paused && by_radio {
                        self.start.recover(Instant::now());
                        log("audio: paused on route loss, waiting for capture");
                    }
                }
            }
            self.playback.owned
        } else {
            self.reconnect_since = None;
            false
        };
        self.vol.tick(want && inj, reconnecting || leaving != RadioExit::Idle, self.last_playing, entering_direct);
        self.vol.mixer_tick();
        let source = crate::carbon::generation();
        if let Ok(mut slot) = MANUAL_PLAY.lock() {
            if !valid_play(*slot, source, want && by_radio, Instant::now()) { *slot = None; }
        }
        let routed = want && inj && crate::inject::feeding();
        let skip = if cfg!(feature = "light") { crate::pad::take_skip() } else { None };
        if ROUTED.swap(routed, Ordering::AcqRel) && !routed {
            crate::inject::discard_radio();
        }
        self.start.tune(want, was_want);
        if CANCEL_START.swap(false, Ordering::AcqRel) || returning || !crate::carbon::autoplay() {
            self.start.accepted();
        }
        self.loud.file_measured(crate::files::take_done()); // local files measured from their files (files.rs)
        let early = songs::EARLY.load(Ordering::Relaxed);
        if early != self.last_early {
            log(&format!("songs: {} retune frame(s) given our text (emitter state {}), {early} in all",
                early.wrapping_sub(self.last_early), songs::EARLY_STATE.load(Ordering::Relaxed)));
            self.last_early = early;
        }
        let sid = crate::inject::sound_id();
        if sid != self.last_sid {
            if sid <= 0xffff && self.last_sid <= 0xffff { log(&format!("inject: station sound id {:#x} -> {sid:#x}", self.last_sid)); }
            self.last_sid = sid;
        }
        let cdb = crate::inject::carrier_db();
        if crate::inject::feeding() && !cdb.is_nan() && cdb.to_bits() != self.last_carrier {
            self.last_carrier = cdb.to_bits();
            log(&format!("inject: carrier song headroom {cdb:+.2} dB, our audio raised by it"));
        }
        if let Some(s) = crate::inject::take_overlap() { log(&format!("inject: {s}")); }
        if crate::inject::feeding() && self.last_stats.elapsed() >= Duration::from_secs(30) {
            self.last_stats = Instant::now();
            log(&format!("inject: {}", crate::inject::stats()));
        }
        // While Light is idle, update the wheel at most once per second.
        // A station change or pending pause always bypasses the idle timer.
        if cfg!(feature = "light") && !want && !self.playback.owned
            && self.metadata_due.is_some_and(|t| Instant::now() < t) {
            return Ok(());
        }
        if self.mgr.is_none() {
            if Instant::now() < self.next_mgr_try { return Ok(()); }
            self.next_mgr_try = Instant::now() + Duration::from_millis(750);
            self.mgr = Some(Manager::RequestAsync()?.join()?);
        }
        let Some(mgr) = self.mgr.as_ref() else { return Ok(()) };
        let sessions = mgr.GetSessions()?;
        let mut spotify: Option<(Session, Status)> = None;
        let other = other_player(crate::carbon::player());
        let mut alternative = None;
        for i in 0..sessions.Size()? {
            let s = sessions.GetAt(i)?;
            let Ok(id) = s.SourceAppUserModelId().map(|id| id.to_string()) else { continue };
            if crate::is_player_session(&id) {
                let Ok(status) = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()) else { continue };
                if status == Status::Playing || spotify.is_none() { spotify = Some((s, status)); }
                if status == Status::Playing { break; }
            } else if self.follow && other.session(&id) {
                if let Ok(status) = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()) {
                    if status == Status::Playing || alternative.is_none() { alternative = Some(status); }
                }
            }
        }
        if self.follow && leaving == RadioExit::Idle && !direct
            && follow_other(spotify.as_ref().map(|(_,s)| *s), alternative,
                self.manual_until.is_some_and(|until| Instant::now() < until)) {
            self.switch_player(other);
            return Ok(());
        }
        let Some((s, status)) = spotify else {
            self.last_playing = false;
            crate::beat::expect_packets(false);
            self.metadata_due = cfg!(feature = "light").then(|| Instant::now() + Duration::from_secs(1));
            if !self.raw.0.is_empty() {
                self.raw = Default::default();
                self.all = None;
                self.read_since = None;
                self.art.clear();
                self.publish_song("", "");
            }
            crate::dance::MUSIC.store(false, Ordering::Relaxed);
            let name = crate::carbon::player().name();
            let state = format!("ours={want} radio_on={on} {name}=not running");
            if want && state != self.last_state {
                log(&format!("Carbon VI [A01] Нет медиасеанса {name}. Откройте приложение и один раз запустите трек."));
            }
            self.state(state);
            return Ok(());
        };
        let playing = status == Status::Playing;
        let was_playing = self.last_playing;
        self.last_playing = playing;
        crate::beat::expect_packets(playing && routed);
        crate::dance::MUSIC.store(playing && !direct, Ordering::Relaxed);
        // spotify_phone patch: start Spotify only when the player tunes in (earbuds on, car radio on the station);
        // after that a pause from the in-game phone app stays a pause instead of being undone every 0.5 s
        if crate::carbon::direct() != direct || crate::carbon::switching() { return Ok(()); }
        if status != Status::Changing {
            self.playback.observe(routed, playing);
        }
        let manual = inj && !matches!(status, Status::Changing | Status::Closed)
            && MANUAL_PLAY.lock().is_ok_and(|mut slot| valid_play(slot.take(), source, want && by_radio, Instant::now()));
        let idle = matches!(status, Status::Paused | Status::Stopped | Status::Opened);
        let cold = inj && want && by_radio && idle && !routed && self.vol.missing_session;
        let auto = self.start.due(can_autostart(routed, cold), status, Instant::now());
        if (manual || auto) && cold && want_now() && !CANCEL_START.load(Ordering::Acquire) {
            if manual { self.start.accepted(); }
            if s.TryPlayAsync()?.join()? {
                self.playback.started(Instant::now());
                log("audio: starting paused player to acquire its first audio session");
                let began = Instant::now();
                let until = began + self.budget.timeout();
                while Instant::now() < until && !STOP.load(Ordering::Acquire)
                    && !crate::carbon::switching() && !CANCEL_START.load(Ordering::Acquire)
                    && source == crate::carbon::generation()
                    && !crate::carbon::direct() && crate::beat::available() && want_now() {
                    if self.vol.acquire_session() {
                        self.start.accepted();
                        self.budget.observe(began.elapsed());
                        ROUTED.store(true, Ordering::Release);
                        log("audio: radio connected after first Play");
                        return Ok(());
                    }
                    std::thread::sleep(Duration::from_millis(15));
                }
                if !crate::carbon::direct() {
                    self.budget.observe(began.elapsed());
                    log("audio: no safe radio route, pausing player");
                    for _ in 0..3 {
                        if crate::carbon::direct() { break; }
                        if s.TryPauseAsync().and_then(|op| op.join()).unwrap_or(false) {
                            self.playback.owned = false;
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(60));
                    }
                }
            }
        } else if (manual || auto) && routed && idle && crate::inject::feeding() {
            if want_now() && !CANCEL_START.load(Ordering::Acquire) && !crate::carbon::direct() && s.TryPlayAsync()?.join()? {
                self.start.accepted();
                self.playback.started(Instant::now());
                log("audio: station selected, requested playback");
            }
        } else if leaving == RadioExit::Pause && status != Status::Changing {
            if !want_now() && !crate::carbon::direct() && self.playback.pause_due(playing, Instant::now()) {
                // Acknowledgement is not confirmation. Keep attenuation until
                // the next playback status confirms the pause or we time out.
                if s.TryPauseAsync()?.join()? {
                    self.start.pause_sent(Instant::now());
                } else {
                    log("audio: player rejected pause, retrying");
                }
            }
        } else if let Some(forward) = skip.filter(|_| routed && by_radio && want_now()) {
            let result = if forward { s.TrySkipNextAsync() } else { s.TrySkipPreviousAsync() };
            if !result.and_then(|op| op.join()).unwrap_or(false) {
                log("audio: player rejected track change");
            }
        }
        // A missing title or slow artwork lookup must not delay the pause on exit.
        // Keep transport responsive even when nobody needs frequent song metadata.
        if !want && !direct && was_playing == playing && self.metadata_due.is_some_and(|t| Instant::now() < t) {
            return Ok(());
        }
        self.metadata_due = Some(Instant::now() + Duration::from_millis(if playing || cfg!(feature = "light") { 900 } else { 2000 }));
        let props = s.TryGetMediaPropertiesAsync()?.join()?;
        let title = props.Title()?.to_string();
        let artist = props.Artist()?.to_string();
        let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
        let track_no = props.TrackNumber().unwrap_or(-1);
        if title.is_empty() && cfg!(feature = "light") && !self.raw.0.is_empty() {
            self.raw = Default::default();
            self.art.clear();
            self.publish_song("", "");
        }
        if !title.is_empty() {
            // the track number too: a local file and the streamed song can share the rest (local is decided anew)
            let raw = (title.clone(), artist.clone(), album.clone(), track_no);
            if raw != self.raw {
                self.raw = raw;
                self.all = None;
                self.read_since = Some(Instant::now());
                self.next_read = Instant::now();
                self.local = None;
                self.local_until = Some(Instant::now() + LOCAL_LOOK);
                self.publish_song(&title, &artist);
            }
            let mut key = crate::loud::key(&title, &artist, &album);
            if crate::carbon::player() == crate::player::Player::Yandex {
                key.insert_str(0, "yandex/");
            }
            if cfg!(feature = "light") || crate::carbon::player() == crate::player::Player::Yandex {
                self.read_since = None;
                self.local = Some(false);
            }
            self.art.tick(&props, &key);
            self.loud.tick(&key, &title, None); // reset before a UI Automation search can stall this thread
            {
            let was_local = self.local;
            // a local file? (loud.rs) A streamed song has a track number (0 for local files, seen 2026-12-10) and links
            // in Spotify's bar; a local file shows there as text. Checked before the artists: a local file has no links.
            if self.local.is_none() {
                // in Spotify's list of local files (files.rs measured it from its file): with no track number, a local
                // file at once (Crashëd Dat Bitch played as streamed, 4 dB too loud, when the bar search missed it
                // after quick skips, 2026-12-12); with one, a local file tagged with one or a streamed song of the same
                // title, artist and album: the bar or the artist links tell, else the list
                let listed = self.loud.has_file(&key);
                if listed && track_no == 0 {
                    self.local = Some(true);
                } else if self.all.is_some() || (track_no != 0 && !listed) {
                    self.local = Some(false);
                } else if self.artists.local_bar(&title) == Some(true) {
                    self.local = Some(true);
                } else if self.local_until.map_or(true, |t| Instant::now() >= t) {
                    // not seen in the bar: listed, a local file; else Spotify's page unreadable: the track number decides
                    self.local = Some(listed || !self.artists.available());
                }
            }
            if self.local == Some(true) { self.read_since = None; } // no artist links to wait for
            self.loud.tick(&key, &title, self.local);
            if was_local.is_none() && self.local == Some(true) && self.loud.is_on() && !self.loud.has_file(&key) {
                crate::files::want(&key); // not measured from its file yet: next
            }
            if let Some(since) = self.read_since {
                let age = since.elapsed();
                match read_wait(age) {
                    None => {
                        self.read_since = None;
                        log(&format!("link: all artists not found for {title} in {} s (shown: {artist})", READ_GIVE_UP.as_secs()));
                    }
                    Some(wait) => if Instant::now() >= self.next_read {
                        self.next_read = Instant::now() + wait;
                        if let Some(a) = self.artists.read(&title, &artist, &album) {
                            if age >= READ_FAST_FOR { log(&format!("link: all artists of {title} found after {} s", age.as_secs())); }
                            self.all = Some(a);
                            self.read_since = None;
                        }
                    },
                }
            }
            }
            self.publish_song(&title, &artist);
        }
        let via = if !by_radio && radio_want { " via=world" } else { "" };
        self.state(format!("ours={want} radio_on={on}{via}{} {}={} {title}",
            if grace { " (grace)" } else { "" }, crate::carbon::player().name(), status_name(status)));
        Ok(())
    }
}

/// Immediately usable session metadata, with the full artist list substituted when it becomes available.
fn song_text(title: &str, artist: &str, all: Option<&[String]>) -> (String, String) {
    let (title, feats) = split_features(title);
    let mut artists = all.map(|a| a.to_vec()).unwrap_or_else(|| tag_artists(artist));
    add_features(&mut artists, feats, all.is_none());
    artists.retain(|a| !a.is_empty());
    (title, crate::artists::join(&artists))
}

// ---- featured artists out of the title (port of radio_link.py's FEAT_RE; byte-wise, never slices inside a char) ----

const BRACKET_WORDS: [&str; 6] = ["featuring", "feat.", "feat", "ft.", "ft", "with"];
const DASH_WORDS: [&str; 4] = ["feat.", "feat", "ft.", "ft"];
const PLAIN_WORDS: [&str; 2] = ["feat.", "ft."];

/// If `s` starts with one of `words` (ASCII, any case) followed by whitespace, the rest after that whitespace.
fn after_word<'a>(s: &'a str, words: &[&str]) -> Option<&'a str> {
    let b = s.as_bytes();
    for w in words {
        let n = w.len();
        if b.len() > n && b[..n].eq_ignore_ascii_case(w.as_bytes()) && b[n].is_ascii_whitespace() {
            return Some(s[n..].trim_start());
        }
    }
    None
}

fn is_word_char(c: Option<char>) -> bool { c.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false) }

/// "A, B & C and D" -> [A, B, C, D] (split on ',' '&' and the word "and", like re.split(r"\s*(?:,|&|\band\b)\s*")).
pub fn split_artists(who: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in who.split([',', '&']) {
        let mut start = 0;
        for (i, _) in part.match_indices("and") {
            if i < start { continue; }
            if !is_word_char(part[..i].chars().next_back()) && !is_word_char(part[i + 3..].chars().next()) {
                out.push(part[start..i].trim().to_string()); start = i + 3;
            }
        }
        out.push(part[start..].trim().to_string());
    }
    out.retain(|a| !a.is_empty());
    out
}

/// The media session's one artist string (a local file's tag) as names, so the wheel joins them like Spotify's list:
/// "Yeat, Lil Uzi Vert" -> [Yeat, Lil Uzi Vert] ("Yeat & Lil Uzi Vert"), "A; B; C" -> "A, B & C". Left whole: a string
/// that already has "&" or the word "and" (already joined, or a name like "Earth, Wind & Fire"); a part starting with
/// "The " stays with the one before (Tyler, The Creator).
fn tag_artists(tag: &str) -> Vec<String> {
    let lower = tag.to_ascii_lowercase();
    if tag.contains('&') || split_artists(&lower.replace([',', ';'], " ")).len() > 1 { return vec![tag.to_string()]; }
    let mut out: Vec<String> = Vec::new();
    for part in tag.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        match out.last_mut() {
            Some(last) if part.get(..4).is_some_and(|w| w.eq_ignore_ascii_case("the ")) => { last.push_str(", "); last.push_str(part); }
            _ => out.push(part.to_string()),
        }
    }
    if out.is_empty() { vec![tag.to_string()] } else { out }
}

/// Appends the featured artists not credited yet. `whole_tag`: `artists` is the media session's one artist string (a
/// local file, whose bar has no artist links, or a song whose bar was not read yet), which can hold several names
/// ("Sheck Wes, Yeat"): its names count as credited too. Spotify's artist list (not `whole_tag`) is not split: an
/// artist with a comma in the name stays one artist.
fn add_features(artists: &mut Vec<String>, feats: Vec<String>, whole_tag: bool) {
    let mut known = artists.clone();
    if whole_tag { for a in artists.iter() { known.extend(split_artists(a)); } }
    for f in feats {
        if !known.iter().any(|a| a.eq_ignore_ascii_case(&f)) { known.push(f.clone()); artists.push(f); }
    }
}

/// "vamp city (with OsamaSon)" -> ("vamp city", [OsamaSon]); "x (feat. A & B)" -> ("x", [A, B]);
/// "x - feat. A" and "x feat. A" -> ("x", [A]).
pub fn split_features(title: &str) -> (String, Vec<String>) {
    let mut t = title.to_string();
    let mut feats = Vec::new();
    // (feat. X) / [ft X] / (with X) anywhere
    let mut search = 0;
    while search < t.len() {
        let b = t.as_bytes();
        let Some(open) = b[search..].iter().position(|&c| c == b'(' || c == b'[').map(|p| p + search) else { break };
        let Some(close) = b[open + 1..].iter().position(|&c| c == b')' || c == b']').map(|p| p + open + 1) else { break };
        if let Some(rest) = after_word(t[open + 1..close].trim_start(), &BRACKET_WORDS) {
            if !rest.is_empty() {
                feats.extend(split_artists(rest));
                let mut start = open;
                while start > 0 && t.as_bytes()[start - 1].is_ascii_whitespace() { start -= 1; }
                t.replace_range(start..close + 1, "");
                search = start;
                continue;
            }
        }
        search = open + 1;
    }
    // trailing " - feat. X" / " feat. X" / " ft. X": at the start of each whitespace run, leftmost first
    let b = t.as_bytes().to_vec();
    for i in 0..b.len() {
        if !b[i].is_ascii_whitespace() || (i > 0 && b[i - 1].is_ascii_whitespace()) { continue; }
        let rest = t[i..].trim_start();
        let hit = rest.strip_prefix('-')
            .filter(|r| r.starts_with(|c: char| c.is_ascii_whitespace()))
            .and_then(|r| after_word(r.trim_start(), &DASH_WORDS))
            .or_else(|| after_word(rest, &PLAIN_WORDS));
        if let Some(who) = hit {
            if !who.is_empty() { feats.extend(split_artists(who)); t.truncate(i); break; }
        }
    }
    let t = t.trim().to_string();
    (if t.is_empty() { title.to_string() } else { t }, feats)
}

/// `key = true` / `key = false` (any spacing and case, `#` comments) in CarbonVI.toml; None = not set.
pub(crate) fn toml_bool(toml: &str, key: &str) -> Option<bool> {
    match toml_value(toml, key)?.as_str() { "true" => Some(true), "false" => Some(false), _ => None }
}

/// A number setting (`local_files_lufs = -14`); last line wins.
fn toml_num(toml: &str, key: &str) -> Option<f64> {
    toml_value(toml, key)?.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn can_autostart(routed: bool, needs_first_session: bool) -> bool {
    routed || needs_first_session
}

fn light_gain_db(toml: &str) -> f32 {
    toml_num(toml, "radio_gain_db").unwrap_or(0.0).clamp(-24.0, 12.0) as f32
}

#[test]
fn light_settings_bound_radio_gain() {
    assert_eq!(light_gain_db(""), 0.0);
    assert_eq!(light_gain_db("radio_gain_db = nan"), 0.0);
    assert_eq!(light_gain_db("radio_gain_db = 12.0 # car"), 12.0);
    assert_eq!(light_gain_db("radio_gain_db = 90"), 12.0);
    assert_eq!(light_gain_db("radio_gain_db = -90"), -24.0);
}

#[test]
fn first_session_is_allowed_in_full_and_light() {
    assert!(!can_autostart(false, false));
    assert!(can_autostart(true, false));
    assert!(can_autostart(false, true));
}

#[test]
fn starts_once_then_pauses_on_exit_and_rearms_on_return() {
    let now = Instant::now();
    let mut start = RadioStart::default();
    let mut player = RadioPlayback::default();
    start.tune(true, false);
    assert!(!start.due(can_autostart(false, false), Status::Paused, now));
    assert!(start.due(can_autostart(false, true), Status::Paused, now));
    start.accepted();
    player.observe(true, true);
    start.tune(true, true);
    assert!(!start.due(true, Status::Paused, now + Duration::from_secs(2)));
    let want = wants_station(false, true, false);
    start.tune(want, true);
    assert_eq!(player.leaving(want, false, now), RadioExit::Grace);
    assert_eq!(player.leaving(want, false, now + GRACE), RadioExit::Pause);
    assert!(!start.due(true, Status::Paused, now + GRACE));
    start.tune(true, false);
    assert!(start.due(true, Status::Paused, now + GRACE));
}

#[test]
fn delayed_play_and_unconfirmed_pause_keep_ownership_until_stopped() {
    let mut player = RadioPlayback::default();
    let now = Instant::now();
    player.started(now);
    player.observe(true, false);
    assert_eq!(player.leaving(false, false, now), RadioExit::Grace);
    assert_eq!(player.leaving(false, false, now + GRACE), RadioExit::Pause);
    assert!(!player.pause_due(false, now + GRACE));
    assert!(player.owned);
    player.observe(false, true);
    assert!(player.pause_due(true, now + GRACE));
    assert!(!player.pause_due(true, now + GRACE + Duration::from_millis(250)));
    assert!(player.pause_due(true, now + GRACE + Duration::from_millis(500)));
    assert!(!player.pause_due(false, now + GRACE + Duration::from_millis(750)));
    assert!(!player.owned);
}

/// The value of `key = value` (comments and whitespace dropped, lowercase; the last line with the key wins).
fn toml_value(toml: &str, key: &str) -> Option<String> {
    toml.lines().rev().find_map(|l| {
        let l: String = l.split('#').next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
        l.strip_prefix(&format!("{}=", key.to_ascii_lowercase())).map(str::to_string)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(s: &str) -> (String, Vec<String>) { split_features(s) }
    fn v(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }
    #[test]
    fn artists_asked_fast_then_slowly_then_not() {
        let s = Duration::from_secs;
        assert_eq!(read_wait(s(0)), Some(READ_EVERY));
        assert_eq!(read_wait(Duration::from_millis(5999)), Some(READ_EVERY));
        assert_eq!(read_wait(s(6)), Some(READ_SLOW_EVERY)); // past 6 s: still asked (it used to stop here)
        assert_eq!(read_wait(s(119)), Some(READ_SLOW_EVERY));
        assert_eq!(read_wait(s(120)), None);
    }
    #[test]
    fn title_is_available_before_artist_enrichment() {
        let initial = song_text("New song (feat. Guest)", "Lead", None);
        assert_eq!(initial, ("New song".into(), "Lead & Guest".into()));
        let full = v(&["Lead", "Producer", "Guest"]);
        let enriched = song_text("New song (feat. Guest)", "Lead", Some(&full));
        assert_eq!(enriched, ("New song".into(), "Lead, Producer & Guest".into()));
        assert_eq!(initial.0, enriched.0);
        assert_eq!(song_text("Next song", "Next artist", None), ("Next song".into(), "Next artist".into()));
    }

    #[test]
    fn settings() {
        assert_eq!(toml_bool("", "pause_on_start"), None);
        assert_eq!(toml_bool("pause_on_start = false\n", "pause_on_start"), Some(false));
        assert_eq!(toml_bool("# radio\n  Pause_On_Start=TRUE  # yes\nauto_update = false", "pause_on_start"), Some(true));
        assert_eq!(toml_bool("# pause_on_start = false", "pause_on_start"), None);
        assert_eq!(toml_bool("pause_on_start = maybe", "pause_on_start"), None);
        assert_eq!(toml_bool("pause_on_start_x = false", "pause_on_start"), None);
        assert_eq!(toml_bool("pause_on_start = true\npause_on_start = false", "pause_on_start"), Some(false));
    }
    #[test]
    fn features() {
        assert_eq!(f("vamp city (with OsamaSon)"), ("vamp city".into(), v(&["OsamaSon"])));
        assert_eq!(f("x (feat. A & B)"), ("x".into(), v(&["A", "B"])));
        assert_eq!(f("FRANCHISE (feat. Young Thug & M.I.A.)"), ("FRANCHISE".into(), v(&["Young Thug", "M.I.A."])));
        assert_eq!(f("Dum, Dumb, and Dumber (with Young Thug & Future)"), ("Dum, Dumb, and Dumber".into(), v(&["Young Thug", "Future"])));
        assert_eq!(f("Song [ft. X, Y and Z]"), ("Song".into(), v(&["X", "Y", "Z"])));
        assert_eq!(f("Song - feat. X"), ("Song".into(), v(&["X"])));
        assert_eq!(f("Song - Feat X & Y"), ("Song".into(), v(&["X", "Y"])));
        assert_eq!(f("Song feat. X and Y"), ("Song".into(), v(&["X", "Y"])));
        assert_eq!(f("Song feat X"), ("Song feat X".into(), v(&[])));          // plain form needs the dot
        assert_eq!(f("Notfeat. X"), ("Notfeat. X".into(), v(&[])));
        assert_eq!(f("(with)"), ("(with)".into(), v(&[])));
        assert_eq!(f("Señorita (feat. Ñandú)"), ("Señorita".into(), v(&["Ñandú"])));
        assert_eq!(f("日本語 (feat. 名前) リミックス"), ("日本語 リミックス".into(), v(&["名前"])));
        assert_eq!(f("(feat. X)"), ("(feat. X)".into(), v(&["X"])));
        assert_eq!(f("Brandy (You're a Fine Girl)"), ("Brandy (You're a Fine Girl)".into(), v(&[])));
        assert_eq!(f("A (feat. Sand Man & Andy)"), ("A".into(), v(&["Sand Man", "Andy"])));
        assert_eq!(f("Remix (with X) - feat. Y"), ("Remix".into(), v(&["X", "Y"])));
        assert_eq!(f("Weird ( unclosed feat. X"), ("Weird ( unclosed".into(), v(&["X"])));
    }
    #[test]
    fn leaving_a_running_vehicle_pauses_even_if_the_car_is_audible() {
        let now = Instant::now();
        let mut radio = RadioPlayback::default();
        radio.observe(true, true);
        let away = wants_station(false, true, false);
        assert_eq!(radio.leaving(away, false, now), RadioExit::Grace);
        assert_eq!(radio.leaving(away, false, now + GRACE), RadioExit::Pause);
    }

    #[test]
    fn world_radios_require_explicit_opt_in() {
        assert!(wants_station(false, true, true));
        assert!(!wants_station(false, false, true));
        assert!(!wants_station(false, true, false));
        assert!(wants_station(true, false, false));
    }
    #[test]
    fn local_file_tags_joined_like_spotify() {
        let s = |artist: &str| song_text("Song", artist, None).1;
        assert_eq!(s("Yeat, Lil Uzi Vert"), "Yeat & Lil Uzi Vert");
        assert_eq!(s("A; B; C"), "A, B & C");
        assert_eq!(s(" A ,, B "), "A & B");
        assert_eq!(s("Yeat"), "Yeat");
        assert_eq!(s("Tyler, The Creator"), "Tyler, The Creator");
        assert_eq!(s("Tyler, The Creator, Kali Uchis"), "Tyler, The Creator & Kali Uchis");
        assert_eq!(s("Earth, Wind & Fire"), "Earth, Wind & Fire");
        assert_eq!(s("Peter, Paul and Mary"), "Peter, Paul and Mary");
        assert_eq!(s("Yeat, Andy"), "Yeat & Andy"); // "and" inside a word
        assert_eq!(s("Señor, Ñandú"), "Señor & Ñandú");
        // with a feature in the title: credited once (was "Sheck Wes, Yeat" + nothing; now joined)
        assert_eq!(song_text("Song (feat. Yeat)", "Sheck Wes, Yeat", None).1, "Sheck Wes & Yeat");
        assert_eq!(song_text("Song (feat. Future)", "Yeat, Lil Uzi Vert", None).1, "Yeat, Lil Uzi Vert & Future");
        // Spotify's own list is never split
        assert_eq!(song_text("Song", "x", Some(&v(&["Tyler, The Creator", "Yeat"]))).1, "Tyler, The Creator & Yeat");
    }
    #[test]
    fn credited_once() {
        let add = |a: &[&str], feats: &[&str], whole: bool| { let mut a = v(a); add_features(&mut a, v(feats), whole); a };
        // a local file: the media session's tag already names them (was "Sheck Wes, Yeat, Sheck Wes & Yeat")
        assert_eq!(add(&["Sheck Wes, Yeat"], &["Sheck Wes", "Yeat"], true), v(&["Sheck Wes, Yeat"]));
        assert_eq!(add(&["Sheck Wes & yeat"], &["Yeat", "Travis Scott"], true), v(&["Sheck Wes & yeat", "Travis Scott"]));
        // Spotify's list: whole names only, each feature once
        assert_eq!(add(&["Tyler, The Creator"], &["Tyler", "Kali Uchis", "Kali Uchis"], false), v(&["Tyler, The Creator", "Tyler", "Kali Uchis"]));
        assert_eq!(add(&["Yeat", "Lyfestyle Corporation"], &["yeat"], false), v(&["Yeat", "Lyfestyle Corporation"]));
    }
}
