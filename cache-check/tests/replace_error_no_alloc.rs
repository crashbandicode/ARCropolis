// Compiled here as test code: the formatter exists only on the Switch and in tests.
#[path = "../../src/replacement/replace_error.rs"]
mod replace_error;
use replace_error::{Kind, LINE_MAX};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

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

#[test]
fn a_failure_line_allocates_nothing() {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let probe = format!("{}", std::hint::black_box(12345u64));
    assert!(ALLOCATIONS.load(Ordering::Relaxed) > before);
    std::hint::black_box(&probe);
    let mut out = [0; LINE_MAX];
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    for kind in [Kind::TooLong, Kind::ReadError, Kind::Lookup, Kind::NoBuffer, Kind::Other] {
        std::hint::black_box(replace_error::line(&mut out, u64::MAX, kind, u64::MAX, u64::MAX, u64::MAX));
    }
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(before, after);
    std::hint::black_box(probe);
}
