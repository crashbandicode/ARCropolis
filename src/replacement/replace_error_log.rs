use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use skyline::nn;

use super::replace_error::{self, Kind, LINE_MAX, LOG_CAP};

const PATH: &[u8] = b"sd:/ultimate/arcropolis/replace-errors.log\0";

static WRITING: AtomicBool = AtomicBool::new(false);
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Appends one line to `sd:/ultimate/arcropolis/replace-errors.log`. Never allocates, never panics, never blocks on
/// another writer (a busy writer or a full file counts the line as dropped).
pub fn record(kind: Kind, hash: u64, needed: u64, available: u64) {
    if WRITING.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
        DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let mut line = [0u8; LINE_MAX];
    let tick = unsafe { nn::os::GetSystemTick() };
    let len = replace_error::line(&mut line, tick, kind, hash, needed, available);
    if !line.get(..len).is_some_and(append) {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
    WRITING.store(false, Ordering::Release);
}

fn append(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    unsafe {
        let _ = nn::fs::CreateFile(PATH.as_ptr(), 0);
        let mut handle = nn::fs::FileHandle { handle: 0 };
        let mode = (nn::fs::OpenMode_OpenMode_Write | nn::fs::OpenMode_OpenMode_Append) as i32;
        if nn::fs::OpenFile(&mut handle, PATH.as_ptr(), mode) != 0 || handle.handle == 0 {
            return false;
        }
        let mut size = 0i64;
        let fits = nn::fs::GetFileSize(&mut size, handle) == 0
            && size >= 0
            && replace_error::admit(size as u64, bytes.len() as u64, LOG_CAP);
        let option = nn::fs::WriteOption { flags: nn::fs::WriteOptionFlag_WriteOptionFlag_Flush as i32 };
        let written = fits && nn::fs::WriteFile(handle, size, bytes.as_ptr(), bytes.len() as u64, &option) == 0;
        nn::fs::CloseFile(handle);
        written
    }
}
