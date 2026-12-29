// Adapted from LimPack, MIT. See licenses/LimPack.txt
//! Local Windows media controls (SMTC) for the selected desktop player.

use crate::player::Player;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Media::MediaPlaybackAutoRepeatMode as Repeat;
use windows::Storage::Streams::DataReader;

/// Covers kept on disk; older ones are deleted.
const MAX_COVERS: usize = 32;
/// Spotify's thumbnails are ~300x300 JPEGs; anything far bigger is not one.
const MAX_THUMB: u64 = 4 << 20;

pub struct Now {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub progress_ms: i64,
    pub duration_ms: i64,
    pub timing: bool,
    /// Path relative to the scripts folder, "" when there is no cover.
    pub cover: String,
    pub tint: Option<[u8;3]>,
    pub shuffle: Option<bool>,
    pub repeat: Option<u8>,
}

#[derive(Default)]
pub struct Smtc {
    pub(crate) player: Player,
    mgr: Option<Manager>,
    song_key: String,
    art: Artwork,
    watch: Option<Watch>,
    timeline: Timeline,
    /// Some desktop builds register an opaque Chromium session.
    session_id: Option<String>,
    id_loaded: bool,
}

// Windows may publish a new title several polls before its thumbnail.
#[derive(Default)]
struct Artwork {
    file: String,
    tint: Option<[u8;3]>,
    revision: u64,
    previous: Option<u64>,
    current: Option<u64>,
    started: Option<Instant>,
    next: Option<Instant>,
}
impl Artwork {
    fn due(&mut self, changed: bool, now: Instant) -> bool {
        if changed {
            self.previous = self.current.take().or(self.previous);
            self.file.clear();
            self.tint = None;
            self.started = Some(now);
        } else if self.next.is_some_and(|t| t > now) {
            return false;
        }
        let age = now.duration_since(*self.started.get_or_insert(now));
        let delay = match age.as_secs() {
            0 => 450,
            1..=2 => 1000,
            3..=7 => 2400,
            _ if self.file.is_empty() => 5000,
            _ => 20000,
        };
        self.next = Some(now + Duration::from_millis(delay));
        true
    }

    fn accepts(&self, hash: u64, now: Instant) -> bool {
        // Consecutive tracks may share an album. Give SMTC a short grace period.
        self.current != Some(hash) && !(self.previous == Some(hash)
            && self.started.is_some_and(|at| now.duration_since(at) < Duration::from_millis(950)))
    }
}

#[derive(Default)]
struct Timeline {
    last_stamp: i64,
    last_duration: i64,
    previous: Option<(i64, i64)>,
}

impl Timeline {
    fn ready(&mut self, changed: bool, stamp: i64, duration: i64) -> bool {
        if changed && self.last_duration > 0 {
            self.previous = Some((self.last_stamp, self.last_duration));
        }
        let current = stamp > 0
            && duration > 0
            && self.previous.is_none_or(|(old_stamp, old_duration)| {
                stamp > old_stamp || duration != old_duration
            });
        if current {
            self.previous = None;
            self.last_stamp = stamp;
            self.last_duration = duration;
        }
        current
    }
}
#[cfg(test)]
mod timeline_tests {
    use super::*;

    #[test]
    fn delayed_cover_replaces_the_old_image_even_for_identical_titles() {
        let now = Instant::now();
        let mut art = Artwork::default();
        assert!(art.due(true, now));
        art.current = Some(7);
        art.file = "before.png".into();
        assert!(!art.due(false, now));
        assert!(art.due(true, now));
        assert!(art.file.is_empty());
        assert!(!art.accepts(7, now));
        assert!(art.accepts(8, now));
        let later = now + Duration::from_secs(2);
        assert!(art.due(false, later));
        assert!(art.accepts(7, later)); // same album
        art.current = Some(7);
        assert!(!art.accepts(7, later));
        assert!(art.accepts(8, later));
        assert!(art.due(false, later + Duration::from_secs(30)));
        assert_ne!(cover_hash(b"first"), cover_hash(b"second"));
    }

    #[test]
    fn cache_drops_old_images_but_protects_current_and_unrelated_files() {
        let dir = std::env::temp_dir().join(format!("duo-art-{}-{}", std::process::id(), filetime_now()));
        std::fs::create_dir(&dir).unwrap();
        let current = dir.join("0000000000000000.glass.png");
        let other = dir.join("custom.png");
        for i in 0..=MAX_COVERS {
            std::fs::write(dir.join(format!("{i:016x}.glass.png")), [1]).unwrap();
        }
        std::fs::write(&other, [2]).unwrap();
        prune(&dir, &current);
        assert!(current.is_file() && other.is_file());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), MAX_COVERS + 1);
        for f in std::fs::read_dir(&dir).unwrap() {
            std::fs::remove_file(f.unwrap().path()).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn new_title_waits_for_matching_windows_timeline() {
        let mut clock = Timeline::default();
        assert!(clock.ready(true, 100, 164_000));
        assert!(!clock.ready(true, 100, 164_000));
        assert!(!clock.ready(false, 100, 164_000));
        assert!(clock.ready(false, 101, 151_000));
        assert!(clock.ready(false, 101, 151_000));
    }
}

/// Where the found session id is kept between runs.
fn id_file(player: Player) -> Option<PathBuf> {
    Some(crate::scripts_dir()?
        .join("carbon_vi")
        .join(player.cache()))
}

/// A plausible app id: short, printable, no path or line breaks.
fn plausible_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 200 && id.chars().all(|c| c.is_ascii_graphic())
}

pub(crate) fn player_windows(player: Player) -> Vec<windows::Win32::Foundation::HWND> {
    use windows::core::{BOOL, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    };

    fn matches_player(pid: u32, player: Player) -> bool {
        let Ok(h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
            return false;
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
        };
        let _ = unsafe { CloseHandle(h) };
        ok.is_ok() && String::from_utf16_lossy(&buf[..len as usize])
            .rsplit('\\').next().is_some_and(|exe| player.executable(exe))
    }

    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let (player, out) = unsafe { &mut *(lparam.0 as *mut (Player, Vec<HWND>)) };
        if unsafe { IsWindowVisible(hwnd) }.as_bool() {
            let mut buf = [0u16; 512];
            let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
            if n > 0 {
                let mut pid = 0u32;
                unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
                if pid != 0 && matches_player(pid, *player) {
                    out.push(hwnd);
                }
            }
        }
        BOOL(1)
    }

    let mut windows = (player, Vec::<HWND>::new());
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut windows as *mut _ as isize)) };
    windows.1
}

fn player_window_titles(player: Player) -> Vec<String> {
    use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
    player_windows(player)
        .into_iter()
        .filter_map(|hwnd| {
            let mut buf = [0u16; 512];
            let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
            (n > 0).then(|| String::from_utf16_lossy(&buf[..n as usize]))
        })
        .collect()
}

impl Smtc {
    pub(crate) fn for_player(player: Player) -> Self {
        Self { player, ..Self::default() }
    }

    pub fn seek(&mut self, ms: i64) -> Option<bool> {
        self.session()?
            .TryChangePlaybackPositionAsync(ms.clamp(0, 86_400_000) * 10_000)
            .ok()?
            .join()
            .ok()
    }

    pub fn session(&mut self) -> Option<Session> {
        if self.mgr.is_none() {
            self.mgr = Manager::RequestAsync().ok()?.join().ok();
        }
        let Ok(sessions) = self.mgr.as_ref()?.GetSessions() else {
            self.mgr = None;
            return None;
        };
        let mut all: Vec<Session> = (0..sessions.Size().ok()?)
            .filter_map(|i| sessions.GetAt(i).ok())
            .collect();
        if all.len() > 1 {
            all.sort_by_cached_key(|s| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).ok() != Some(Status::Playing));
        }
        let id_of = |s: &Session| {
            s.SourceAppUserModelId()
                .map(|id| id.to_string())
                .unwrap_or_default()
        };
        if !self.id_loaded {
            self.id_loaded = true;
            if let Some(text) = id_file(self.player).and_then(|p| std::fs::read_to_string(p).ok()) {
                let id = text.trim().to_string();
                if plausible_id(&id) {
                    self.session_id = Some(id);
                }
            }
        }

        // Prefer a named session over an opaque id learned from the player window.
        if let Some(s) = all.iter().find(|s| self.player.session(&id_of(s))) {
            return Some(s.clone());
        }
        if let Some(s) = all.iter().find(|s| {
            let id = id_of(s);
            self.session_id.as_deref() == Some(id.as_str())
        }) {
            return Some(s.clone());
        }
        let titles = player_window_titles(self.player);
        if titles.is_empty() {
            return None;
        }
        for s in &all {
            let id = id_of(s);
            if !id.starts_with("Chromium.") || !plausible_id(&id) {
                continue;
            }
            let Some(props) = s
                .TryGetMediaPropertiesAsync()
                .ok()
                .and_then(|op| op.join().ok())
            else {
                continue;
            };
            let title = props.Title().map(|t| t.to_string()).unwrap_or_default();
            if title.is_empty() {
                continue;
            }
            let artist = props.Artist().map(|t| t.to_string()).unwrap_or_default();
            if titles.iter().any(|w| {
                let text = w.trim_end_matches(" — Яндекс Музыка").replace(" — ", " - ");
                text == format!("{artist} - {title}") || text == format!("{title} - {artist}")
                    || (artist.is_empty() && text == title)
            }) {
                crate::log(&format!("{}: session found by window title ({id})", self.player.name()));
                if self.session_id.as_deref() != Some(id.as_str()) {
                    if let Some(path) = id_file(self.player) {
                        let _ = std::fs::write(path, &id);
                    }
                }
                self.session_id = Some(id);
                return Some(s.clone());
            }
        }
        None
    }

    /// What Spotify plays now; None when Spotify is not running.
    pub fn playing_track(&mut self) -> Option<(String,String)> {
        let s = self.session()?;
        if s.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != Status::Playing {return None;}
        let props = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        Some((props.Title().ok()?.to_string(),props.Artist().ok()?.to_string()))
    }

    pub fn track_matches(&mut self, title:&str, artist:&str) -> bool {
        let Some(props) = self.session().and_then(|s| s.TryGetMediaPropertiesAsync().ok()?.join().ok()) else {return false};
        props.Title().is_ok_and(|t| t.to_string()==title) && props.Artist().is_ok_and(|a| a.to_string()==artist)
    }

    pub fn only_playing(&mut self) -> Option<Player> {
        let _ = self.session();
        let sessions = self.mgr.as_ref()?.GetSessions().ok()?;
        let mut active = None;
        for i in 0..sessions.Size().ok()? {
            let item = sessions.GetAt(i).ok()?;
            if item.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != Status::Playing { continue; }
            let id = item.SourceAppUserModelId().ok()?.to_string();
            for p in [Player::Spotify,Player::Yandex] {
                if p.session(&id) {
                    if active.is_some_and(|other| other!=p) {return None;}
                    active=Some(p);
                }
            }
        }
        active
    }

    pub fn now(&mut self, worker: &mut CoverWorker) -> Option<Now> {
        let s = self.session()?;
        if !self.watch.as_ref().is_some_and(|w| w.session == s) {
            self.watch = Watch::new(&s);
            self.art.next = None;
        }
        let dirty = self.watch.as_ref().is_some_and(|w| w.dirty.swap(false, Ordering::AcqRel));
        let info = s.GetPlaybackInfo().ok()?;
        let playing = info.PlaybackStatus().ok() == Some(Status::Playing);
        let shuffle = info
            .IsShuffleActive()
            .ok()
            .and_then(|value| value.Value().ok());
        let repeat = info
            .AutoRepeatMode()
            .ok()
            .and_then(|mode| mode.Value().ok())
            .map(|mode| match mode {
                Repeat::List => 1,
                Repeat::Track => 2,
                _ => 0,
            });
        let props = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let title = props.Title().map(|t| t.to_string()).unwrap_or_default();
        let artist = props.Artist().map(|t| t.to_string()).unwrap_or_default();
        let album = props
            .AlbumTitle()
            .map(|t| t.to_string())
            .unwrap_or_default();
        // Position is as of LastUpdatedTime; move it on to now while playing.
        let (mut progress_ms, mut duration_ms, mut stamp) = (0, 0, 0);
        if let Ok(t) = s.GetTimelineProperties() {
            let pos = t.Position().map(|p| p.Duration).unwrap_or(0);
            let end = t.EndTime().map(|p| p.Duration).unwrap_or(0);
            let upd = t.LastUpdatedTime().map(|d| d.UniversalTime).unwrap_or(0);
            stamp = upd;
            let ahead = if playing && upd > 0 {
                (filetime_now() - upd).max(0)
            } else {
                0
            };
            duration_ms = end / 10_000;
            progress_ms = ((pos + ahead) / 10_000).clamp(0, duration_ms.max(0));
        }

        let number = props.TrackNumber().unwrap_or(-1);
        let key = format!("{}\u{1}{title}\u{1}{artist}\u{1}{album}\u{1}{number}", self.player.name());
        let changed = !title.is_empty() && key != self.song_key;
        let timing = !title.is_empty() && self.timeline.ready(changed, stamp, duration_ms);
        let now = Instant::now();
        if dirty || changed || title.is_empty() {
            self.art.revision = worker.invalidate();
            self.art.next = None;
        }
        if !title.is_empty() {
            if self.art.due(changed, now) {
                self.song_key = key;
                if !worker.request(self.art.revision, props, self.art.current) {
                    self.art.next = None;
                }
            }
            for (revision,hash,file,tint) in worker.results.try_iter() {
                if revision == self.art.revision && self.art.accepts(hash,now) {
                    self.art.current = Some(hash);
                    self.art.file = file;
                    self.art.tint = Some(tint);
                }
            }
        }
        Some(Now {
            playing,
            title,
            artist,
            progress_ms,
            duration_ms,
            timing,
            cover: self.art.file.clone(),
            tint: self.art.tint,
            shuffle,
            repeat,
        })
    }

    /// Each returns None when Spotify is not running, else whether Spotify accepted.
    pub fn toggle(&mut self) -> Option<bool> {
        self.session()?.TryTogglePlayPauseAsync().ok()?.join().ok()
    }
    pub fn play(&mut self) -> Option<bool> {
        let session = self.session()?;
        if session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? == Status::Playing {
            return Some(true);
        }
        session.TryPlayAsync().ok()?.join().ok()
    }
    pub fn pause(&mut self) -> Option<bool> {
        self.session()?.TryPauseAsync().ok()?.join().ok()
    }
    pub fn pause_if_playing(&mut self) -> Option<bool> {
        let session = self.session()?;
        if session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != Status::Playing {
            return Some(false);
        }
        session.TryPauseAsync().ok()?.join().ok()
    }
    pub fn next_track(&mut self) -> Option<bool> {
        self.session()?.TrySkipNextAsync().ok()?.join().ok()
    }
    pub fn prev(&mut self) -> Option<bool> {
        self.session()?.TrySkipPreviousAsync().ok()?.join().ok()
    }

    pub fn toggle_shuffle(&mut self) -> Option<bool> {
        let session = self.session()?;
        let info = session.GetPlaybackInfo().ok()?;
        let enabled = info.IsShuffleActive().ok()?.Value().ok()?;
        session
            .TryChangeShuffleActiveAsync(!enabled)
            .ok()?
            .join()
            .ok()
    }

    pub fn cycle_repeat(&mut self) -> Option<bool> {
        let session = self.session()?;
        let mode = session
            .GetPlaybackInfo()
            .ok()?
            .AutoRepeatMode()
            .ok()?
            .Value()
            .ok()?;
        let next = match mode {
            Repeat::None => Repeat::List,
            Repeat::List => Repeat::Track,
            _ => Repeat::None,
        };
        session.TryChangeAutoRepeatModeAsync(next).ok()?.join().ok()
    }
}

/// Windows FILETIME now (100 ns since 1601), the unit SMTC timestamps use.
fn filetime_now() -> i64 {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (d.as_nanos() / 100) as i64 + 116_444_736_000_000_000
}

fn cover_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

use std::sync::{Arc,atomic::{AtomicBool,AtomicU64,Ordering},mpsc};
use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,MediaPropertiesChangedEventArgs};

struct Watch {
    session: Session,
    token: i64,
    dirty: Arc<AtomicBool>,
}
impl Watch {
    fn new(session:&Session) -> Option<Self> {
        let dirty = Arc::new(AtomicBool::new(false));
        let flag = dirty.clone();
        let handler = windows::Foundation::TypedEventHandler::<Session,MediaPropertiesChangedEventArgs>::new(move |_,_| {
            flag.store(true,Ordering::Release);
            Ok(())
        });
        let token = session.MediaPropertiesChanged(&handler).ok()?;
        Some(Self { session:session.clone(), token,dirty })
    }
}
impl Drop for Watch {
    fn drop(&mut self) { let _ = self.session.RemoveMediaPropertiesChanged(self.token); }
}

// At most one thumbnail decoding and one waiting. Retire work on song or service changes.
pub struct CoverWorker {
    revision: Arc<AtomicU64>,
    tx: Option<mpsc::SyncSender<(u64,Properties,Option<u64>)>>,
    results: mpsc::Receiver<(u64,u64,String,[u8;3])>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl CoverWorker {
    pub fn new() -> Self {
        let revision = Arc::new(AtomicU64::new(0));
        let current = revision.clone();
        let (tx,rx) = mpsc::sync_channel::<(u64,Properties,Option<u64>)>(1);
        let (out,results) = mpsc::sync_channel(2);
        let thread = std::thread::spawn(move || {
            use windows::Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED};
            let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
            while let Ok((id,props,previous)) = rx.recv() {
                if id != current.load(Ordering::Acquire) {continue;}
                let Some(bytes) = thumbnail(&props) else { continue };
                let hash = cover_hash(&bytes);
                if previous == Some(hash) || id != current.load(Ordering::Acquire) {continue;}
                if let Some((file,tint)) = save_cover(&bytes,hash) {
                    if id == current.load(Ordering::Acquire) {
                        let _ = out.try_send((id,hash,file,tint));
                    }
                }
            }
            if init {unsafe {RoUninitialize()}}
        });
        Self { revision,tx:Some(tx),results,thread:Some(thread) }
    }
    fn invalidate(&mut self) -> u64 {
        let id = self.revision.fetch_add(1,Ordering::AcqRel)+1;
        while self.results.try_recv().is_ok() {}
        id
    }
    fn request(&self, id:u64, props:Properties, previous:Option<u64>) -> bool {
        self.tx.as_ref().is_some_and(|tx| tx.try_send((id,props,previous)).is_ok())
    }
}
impl Drop for CoverWorker {
    fn drop(&mut self) {
        self.invalidate();
        self.tx.take();
        if let Some(task) = self.thread.take() { let _ = task.join(); }
    }
}

fn thumbnail(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    let stream = props.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_THUMB { return None; }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    let n = reader.LoadAsync(size as u32).ok()?.join().ok()?;
    if u64::from(n) != size { return None; }
    let mut bytes = vec![0u8; n as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}

pub(crate) static SCREEN: AtomicBool = AtomicBool::new(false);

// Phone Glass caches by path. Name each PNG after the actual thumbnail bytes.
// Store just the prepared image, avoiding a second raw file and redundant decodes.
fn save_cover(bytes: &[u8], hash: u64) -> Option<(String,[u8;3])> {
    let screen = SCREEN.load(Ordering::Acquire);
    let kind = if screen { "phone" } else { "glass" };
    let rel = format!("carbon_vi/covers/{hash:016x}.{kind}.png");
    let path = crate::scripts_dir()?.join(&rel);
    let dir = path.parent()?;
    let (png,tint) = crate::cover::prepare(bytes,screen)?;
    if !path.is_file() {
        std::fs::create_dir_all(dir).ok()?;
        write_cover(&path, &png).ok()?;
        prune(dir, &path);
    }
    Some((rel,tint))
}

fn write_cover(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    // Write then rename: the game never reads half a file.
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, bytes)?;
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(tmp);
        return Err(error);
    }
    Ok(())
}

fn prune(dir: &std::path::Path, current: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<_> = rd
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name().to_str().is_some_and(|s| {
                ((s.len() == 20 && s.ends_with(".jpg"))
                    || (s.len() == 26 && (s.ends_with(".glass.png") || s.ends_with(".phone.png"))))
                    && s.bytes().take(16).all(|c| c.is_ascii_hexdigit())
            })
        })
        .filter(|e| e.path() != current)
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() < MAX_COVERS {
        return;
    }
    files.sort();
    for (_, p) in &files[..=files.len() - MAX_COVERS] {
        if std::fs::remove_file(p).is_ok() && p.extension().is_some_and(|e| e == "jpg") {
            let _ = std::fs::remove_file(p.with_extension("png"));
            let _ = std::fs::remove_file(p.with_extension("linear.png"));
        }
    }
}
