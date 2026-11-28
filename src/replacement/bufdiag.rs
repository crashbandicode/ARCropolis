use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use skyline::nn;

use super::bufstate::{self, Class, Line, MemoryInfo, Query, ALARM_MAX, INIT_CAP, LINE_MAX, LOG_CAP, NOTE_MAX};
use crate::resource::InflateFile;

static HANDLE: AtomicU64 = AtomicU64::new(0);
static OFFSET: AtomicU64 = AtomicU64::new(0);
static WRITING: AtomicBool = AtomicBool::new(false);
static LAST_FILE: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static ALARMS: AtomicU32 = AtomicU32::new(0);
static NOTES: [AtomicU64; NOTE_MAX] = [const { AtomicU64::new(0) }; NOTE_MAX];
static DROPPED: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "inflate-diag-cost")]
static FILES: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "inflate-diag-cost")]
static QUERIES: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "inflate-diag-cost")]
static QUERY_TICKS: AtomicU64 = AtomicU64::new(0);
#[cfg(feature = "inflate-diag-cost")]
static OBSERVE_TICKS: AtomicU64 = AtomicU64::new(0);

const PATH: &[u8] = b"sd:/ultimate/arcropolis/inflate-buffer-state.log\0";

pub fn init() {
    let _ = std::fs::create_dir_all("sd:/ultimate/arcropolis");
    unsafe {
        let _ = nn::fs::CreateFile(PATH.as_ptr(), 0);
        let mut handle = nn::fs::FileHandle { handle: 0 };
        let mode = (nn::fs::OpenMode_OpenMode_Write | nn::fs::OpenMode_OpenMode_Append) as i32;
        if nn::fs::OpenFile(&mut handle, PATH.as_ptr(), mode) != 0 {
            return;
        }
        if handle.handle == 0 {
            return;
        }
        let mut offset = 0i64;
        if nn::fs::GetFileSize(&mut offset, handle) != 0 || offset < 0 {
            nn::fs::CloseFile(handle);
            return;
        }
        OFFSET.store(offset as u64, Ordering::Relaxed);
        HANDLE.store(handle.handle, Ordering::Relaxed);
        let mut buffer = [0u8; LINE_MAX];
        let tick = nn::os::GetSystemTick();
        let n = bufstate::init_line(&mut buffer, tick, concat!(env!("CARGO_PKG_VERSION"), "-inflate-diag"), offset as u64);
        if let Some(bytes) = buffer.get(..n) {
            write_bytes(bytes, INIT_CAP);
        }
    }
}

pub fn note_file(hash: u64) {
    LAST_FILE.store(hash, Ordering::Relaxed);
    #[cfg(feature = "inflate-diag-cost")]
    FILES.fetch_add(1, Ordering::Relaxed);
}

fn query(address: u64) -> Query {
    #[cfg(feature = "inflate-diag-cost")]
    let start = unsafe { nn::os::GetSystemTick() };
    let mut info = MemoryInfo::default();
    let result: u64;
    unsafe {
        core::arch::asm!(
            "svc 0x6",
            inout("x0") &mut info as *mut MemoryInfo as u64 => result,
            lateout("x1") _,
            in("x2") address,
            clobber_abi("C"),
            options(nostack),
        );
    }
    #[cfg(feature = "inflate-diag-cost")]
    {
        let end = unsafe { nn::os::GetSystemTick() };
        QUERY_TICKS.fetch_add(end.wrapping_sub(start), Ordering::Relaxed);
        QUERIES.fetch_add(1, Ordering::Relaxed);
    }
    if result as u32 == 0 {
        Query::Block(info)
    } else {
        Query::Failed(result as u32)
    }
}

fn acquire_writer() -> bool {
    WRITING.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok()
}

fn write_locked(bytes: &[u8], cap: u64) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let handle = HANDLE.load(Ordering::Relaxed);
    let offset = OFFSET.load(Ordering::Relaxed);
    if handle == 0 || !bufstate::admit(offset, bytes.len() as u64, cap) {
        return false;
    }
    let option = nn::fs::WriteOption { flags: nn::fs::WriteOptionFlag_WriteOptionFlag_Flush as i32 };
    let result = unsafe {
        nn::fs::WriteFile(nn::fs::FileHandle { handle }, offset as i64, bytes.as_ptr(), bytes.len() as u64, &option)
    };
    if result == 0 {
        OFFSET.store(offset.saturating_add(bytes.len() as u64), Ordering::Relaxed);
        true
    } else {
        false
    }
}

fn write_bytes(bytes: &[u8], cap: u64) {
    if acquire_writer() {
        let _ = write_locked(bytes, cap);
        WRITING.store(false, Ordering::Release);
    }
}

fn write_anomaly(kind: &str, call: u64, address: u64, len: u64, first: &Query, second: Option<&Query>) {
    if !acquire_writer() {
        DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let mut buffer = [0u8; LINE_MAX];
    let tick = unsafe { nn::os::GetSystemTick() };
    let line = Line {
        kind, tick, call, address, len, first, second,
        last_file: LAST_FILE.load(Ordering::Relaxed),
        dropped: DROPPED.load(Ordering::Relaxed),
    };
    let n = bufstate::line(&mut buffer, &line);
    if !buffer.get(..n).is_some_and(|bytes| write_locked(bytes, LOG_CAP)) {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
    WRITING.store(false, Ordering::Release);
}

#[cfg(feature = "inflate-diag-cost")]
fn write_stats() {
    if !acquire_writer() {
        return;
    }
    let mut buffer = [0u8; LINE_MAX];
    let stats = bufstate::Stats {
        files: FILES.load(Ordering::Relaxed),
        calls: CALLS.load(Ordering::Relaxed),
        queries: QUERIES.load(Ordering::Relaxed),
        alarms: ALARMS.load(Ordering::Relaxed) as u64,
        notes: NOTES.iter().filter(|slot| slot.load(Ordering::Relaxed) != 0).count() as u64,
        dropped: DROPPED.load(Ordering::Relaxed),
        query_ticks: QUERY_TICKS.load(Ordering::Relaxed),
        observe_ticks: OBSERVE_TICKS.load(Ordering::Relaxed),
    };
    let tick = unsafe { nn::os::GetSystemTick() };
    let n = bufstate::stats_line(&mut buffer, tick, &stats);
    if let Some(bytes) = buffer.get(..n) {
        let _ = write_locked(bytes, LOG_CAP);
    }
    WRITING.store(false, Ordering::Release);
}

#[inline(never)]
pub fn observe(out: &InflateFile) {
    #[cfg(feature = "inflate-diag-cost")]
    let start = unsafe { nn::os::GetSystemTick() };
    let call = CALLS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let address = out.content as u64;
    let len = out.size as u64;
    let first = query(address);
    let second = bufstate::next_address(&first, address, len).map(query);
    match bufstate::classify(&first, second.as_ref()) {
        Class::Quiet => {}
        Class::Alarm => {
            if ALARMS.fetch_add(1, Ordering::Relaxed) < ALARM_MAX {
                write_anomaly("alarm", call, address, len, &first, second.as_ref());
            } else {
                DROPPED.fetch_add(1, Ordering::Relaxed);
            }
        }
        Class::Note(sig) => {
            if bufstate::claim_note(&NOTES, sig) {
                write_anomaly("note", call, address, len, &first, second.as_ref());
            }
        }
    }
    #[cfg(feature = "inflate-diag-cost")]
    {
        let end = unsafe { nn::os::GetSystemTick() };
        OBSERVE_TICKS.fetch_add(end.wrapping_sub(start), Ordering::Relaxed);
        if bufstate::stats_due(call) {
            write_stats();
        }
    }
}
