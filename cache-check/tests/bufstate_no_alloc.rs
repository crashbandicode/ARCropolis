use arcropolis_cache_check::bufstate::{self, Line, MemoryInfo, Query, Stats, LINE_MAX, LOG_CAP, NOTE_MAX};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

struct CountingAllocator;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn count() -> usize {
    ALLOCATIONS.load(Ordering::Relaxed)
}

#[test]
fn bufstate_formats_and_classifies_without_allocating() {
    let before = count();
    let s = format!("{}", std::hint::black_box(12345u64));
    assert!(count() > before);
    std::hint::black_box(&s);

    let heap = MemoryInfo { address: 0x1000, size: 0x1000, state: 0x0004_0005, permission: 3, ..MemoryInfo::default() };
    let quiet = Query::Block(heap);
    let alarm = Query::Block(MemoryInfo { permission: 0, attributes: 1, ..heap });
    let note = Query::Block(MemoryInfo { state: 0xb, ..heap });
    let widest = Query::Block(MemoryInfo { address: u64::MAX, size: u64::MAX, state: u32::MAX, attributes: u32::MAX, permission: u32::MAX, ipc: u32::MAX, device: u32::MAX, padding: u32::MAX });
    let single = Line { kind: "alarm", tick: 1, call: 2, address: 0x1000, len: 0x100, last_file: 3, first: &alarm, second: None, dropped: 7 };
    let wide = Line { kind: "alarm", tick: u64::MAX, call: u64::MAX, address: u64::MAX, len: u64::MAX, last_file: u64::MAX, first: &widest, second: Some(&widest), dropped: u64::MAX };
    let table: [AtomicU64; NOTE_MAX] = core::array::from_fn(|_| AtomicU64::new(0));
    let stats = Stats { files: 1, calls: 1024, queries: 2, alarms: 3, notes: 4, dropped: 5, query_ticks: 6, observe_ticks: 7 };
    let mut out = [0u8; LINE_MAX];
    let mut short = [0u8; 96];

    let before = count();
    std::hint::black_box(bufstate::classify(&quiet, None));
    std::hint::black_box(bufstate::classify(&alarm, None));
    std::hint::black_box(bufstate::classify(&note, None));
    std::hint::black_box(bufstate::next_address(&quiet, 0x1f00, 0x200));
    std::hint::black_box(bufstate::covers(&heap, 0x1100, 0x500));
    std::hint::black_box(bufstate::signature(&heap));
    std::hint::black_box(bufstate::claim_note(&table, 7));
    std::hint::black_box(bufstate::admit(0, 1, LOG_CAP));
    std::hint::black_box(bufstate::line(&mut out, &single));
    std::hint::black_box(bufstate::line(&mut out, &wide));
    std::hint::black_box(bufstate::line(&mut short, &single));
    std::hint::black_box(bufstate::init_line(&mut out, 1, "test", 0));
    std::hint::black_box(bufstate::stats_line(&mut out, 1, &stats));
    std::hint::black_box(bufstate::stats_due(1024));
    let after = count();
    assert_eq!(before, after);
    std::hint::black_box(s);
}
