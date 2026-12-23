//! Station selection for the player's vehicle, using the game's own request list.
//! Request layout and build markers from Radio Wheel by qub3d2 (MIT).
use crate::{game, setup};
use std::mem::{size_of, zeroed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows_sys::Win32::System::Memory::{
    VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_READWRITE, PAGE_WRITECOPY,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const STATION_REQUESTS: (usize, usize) = (0x294, 0x298);
const POWER_REQUESTS: (usize, usize) = (0x2b4, 0x2b8);
const RADIO_POWER: usize = 0x3d7;
const REQUEST_TIME: Duration = Duration::from_secs(3);

static VERIFIED: OnceLock<bool> = OnceLock::new();
static PENDING: Mutex<Option<Selection>> = Mutex::new(None);

unsafe fn supported(image: usize) -> bool {
    *VERIFIED.get_or_init(|| {
        setup::copy::<14>(image + 0x2432456)
            == Some([0x48, 0x8b, 0x86, 0xc0, 0x01, 0, 0, 0x48, 0x8b, 0xbe, 0xd0, 0x01, 0, 0])
            && setup::copy::<25>(image + 0x5259e40)
                == Some([0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0xb9, 0x94, 0x02, 0, 0, 0,
                    0x48, 0x89, 0xd0, 0x74, 0x70, 0x48, 0x8b, 0x91, 0x98, 0x02, 0, 0])
            && setup::copy::<25>(image + 0x5259d40)
                == Some([0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0xb9, 0xb4, 0x02, 0, 0, 0,
                    0x48, 0x89, 0xd0, 0x74, 0x59, 0x48, 0x8b, 0x91, 0xb8, 0x02, 0, 0])
            && setup::copy::<25>(image + 0x24323af)
                == Some([0x8b, 0x86, 0, 2, 0, 0, 0x83, 0xf8, 1, 0x74, 0x09, 0x83, 0xf8, 2, 0x75,
                    0x0c, 0x31, 0xc0, 0xeb, 0x02, 0xb0, 1, 0x88, 0x86, 0xd7])
    })
}

unsafe fn first_record(emitter: usize, (count, list): (usize, usize)) -> Option<usize> {
    let count = u32::from_le_bytes(setup::copy(emitter + count)?);
    if !(1..=64).contains(&count) {
        return None;
    }
    let address = usize::from_le_bytes(setup::copy(emitter + list)?);
    (address > 0x10000).then_some(address)
}

struct Change<const N: usize> {
    address: usize,
    previous: [u8; N],
    requested: [u8; N],
}

impl<const N: usize> Change<N> {
    unsafe fn write(&self, before: &[u8; N], after: &[u8; N]) -> bool {
        let mut region: MEMORY_BASIC_INFORMATION = zeroed();
        if VirtualQuery(self.address as _, &mut region, size_of::<MEMORY_BASIC_INFORMATION>()) == 0
            || region.State != MEM_COMMIT
            || !matches!(region.Protect, PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
            || self.address - region.BaseAddress as usize + N > region.RegionSize
            || setup::copy::<N>(self.address).as_ref() != Some(before)
        {
            return false;
        }
        let mut written = 0;
        WriteProcessMemory(GetCurrentProcess(), self.address as _, after.as_ptr() as _, N, &mut written) != 0
            && written == N
    }

    unsafe fn undo(&self, record: Option<usize>) {
        if record == Some(self.address) {
            self.write(&self.requested, &self.previous);
        }
    }
}

struct Selection {
    emitter: usize,
    target: usize,
    station: Change<12>,
    power: Option<Change<8>>,
    started: Instant,
}

impl Selection {
    unsafe fn begin(emitter: usize, target: usize) -> Option<Self> {
        let address = first_record(emitter, STATION_REQUESTS)?;
        let previous = setup::copy::<12>(address)?;
        let mut requested = previous;
        requested[..8].copy_from_slice(&target.to_le_bytes());
        let sequence = u32::from_le_bytes(previous[8..].try_into().ok()?);
        requested[8..].copy_from_slice(&sequence.wrapping_add(1).to_le_bytes());
        let station = Change { address, previous, requested };

        let address = first_record(emitter, POWER_REQUESTS)?;
        let previous = setup::copy::<8>(address)?;
        let flag = setup::copy::<1>(emitter + RADIO_POWER)?[0];
        let power = if flag == 0 || previous[..4] != 1u32.to_le_bytes() {
            let mut requested = previous;
            requested[..4].copy_from_slice(&1u32.to_le_bytes());
            let sequence = u32::from_le_bytes(previous[4..].try_into().ok()?);
            requested[4..].copy_from_slice(&sequence.wrapping_add(1).to_le_bytes());
            Some(Change { address, previous, requested })
        } else {
            None
        };
        if !station.write(&station.previous, &station.requested) {
            return None;
        }
        if let Some(power) = &power {
            if !power.write(&power.previous, &power.requested) {
                station.undo(first_record(emitter, STATION_REQUESTS));
                return None;
            }
        }
        Some(Self { emitter, target, station, power, started: Instant::now() })
    }

    unsafe fn selected(&self) -> bool {
        setup::copy::<1>(self.emitter + RADIO_POWER).is_some_and(|flag| flag[0] != 0)
            && setup::copy::<8>(self.emitter + game::EM_STATION).map(usize::from_le_bytes) == Some(self.target)
    }

    unsafe fn undo(&self) {
        self.station.undo(first_record(self.emitter, STATION_REQUESTS));
        if let Some(power) = &self.power {
            power.undo(first_record(self.emitter, POWER_REQUESTS));
        }
    }
}

/// Called from VISE's script tick. Returns 1 while awaiting the game, 2 when
/// the receiver switched, and 0 if no request can be made or confirmed.
#[no_mangle]
pub unsafe extern "system" fn carbon_vi_station_step(phase: u32) -> u32 {
    let image = crate::image_base();
    if phase > 2 || image == 0 || !crate::build_ok() || !supported(image) {
        return 0;
    }
    let Ok(mut pending) = PENDING.try_lock() else { return 0 };
    let radio = game::radio_object(image);
    let emitter = if radio == 0 { 0 } else { game::player_emitter(image, radio) };
    let target = setup::CLONE.load(std::sync::atomic::Ordering::Acquire);
    if let Some(selection) = pending.take() {
        if emitter == selection.emitter {
            if selection.selected() {
                return 2;
            }
            if phase == 0 && selection.started.elapsed() < REQUEST_TIME {
                *pending = Some(selection);
                return 1;
            }
            selection.undo();
        }
    }
    if phase != 1 || emitter == 0 || target == 0 {
        return 0;
    }
    *pending = Selection::begin(emitter, target);
    u32::from(pending.is_some())
}
