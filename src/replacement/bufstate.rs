#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryInfo {
    pub address: u64,
    pub size: u64,
    pub state: u32,
    pub attributes: u32,
    pub permission: u32,
    pub ipc: u32,
    pub device: u32,
    pub padding: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    Failed(u32),
    Block(MemoryInfo),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Quiet,
    Note(u64),
    Alarm,
}

pub const TYPE_FREE: u32 = 0;
pub const TYPE_HEAP: u32 = 5;
pub const PERM_RW: u32 = 3;
pub const LINE_MAX: usize = 512;
pub const ALARM_MAX: u32 = 48;
pub const NOTE_MAX: usize = 8;
pub const LOG_CAP: u64 = 64 * 1024;
pub const INIT_CAP: u64 = 32 * 1024;

pub fn signature(_: &MemoryInfo) -> u64 { 0 }
pub fn covers(_: &MemoryInfo, _: u64, _: u64) -> bool { false }
pub fn next_address(_: &Query, _: u64, _: u64) -> Option<u64> { None }
pub fn classify(_: &Query, _: Option<&Query>) -> Class { Class::Quiet }
pub fn claim_note(_: &[core::sync::atomic::AtomicU64], _: u64) -> bool { false }
pub fn admit(_: u64, _: u64, _: u64) -> bool { false }
pub fn line(_: &mut [u8], _: &str, _: u64, _: u64, _: u64, _: u64, _: u64, _: &Query, _: Option<&Query>) -> usize { 0 }
pub fn init_line(_: &mut [u8], _: u64, _: &str, _: u64) -> usize { 0 }
pub fn stats_line(_: &mut [u8], _: u64, _: &Stats) -> usize { 0 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub files: u64,
    pub calls: u64,
    pub queries: u64,
    pub alarms: u64,
    pub notes: u64,
    pub skipped: u64,
    pub query_ticks: u64,
    pub observe_ticks: u64,
}

pub fn stats_due(_: u64) -> bool { false }

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicU64;

    fn heap() -> MemoryInfo {
        MemoryInfo { address: 0x1000, size: 0x1000, state: 0x00040005, permission: 3, ..MemoryInfo::default() }
    }

    fn rendered(first: &Query, second: Option<&Query>) -> String {
        let mut out = [0u8; LINE_MAX];
        let n = line(&mut out, "alarm", 1, 2, 0x1f00, 0x200, 0, first, second);
        String::from_utf8(out[..n].to_vec()).unwrap()
    }

    #[test]
    fn plain_heap_is_quiet() {
        let info = heap();
        assert!(covers(&info, 0x1100, 0x500));
        assert_eq!(classify(&Query::Block(info), None), Class::Quiet);
    }

    #[test]
    fn locked_heap_is_an_alarm() {
        assert_eq!(classify(&Query::Block(MemoryInfo { permission: 0, attributes: 1, ..heap() }), None), Class::Alarm);
    }

    #[test]
    fn free_block_is_an_alarm() {
        assert_eq!(classify(&Query::Block(MemoryInfo { state: 0, permission: 0, ..heap() }), None), Class::Alarm);
    }

    #[test]
    fn read_only_block_is_an_alarm() {
        assert_eq!(classify(&Query::Block(MemoryInfo { permission: 1, ..heap() }), None), Class::Alarm);
    }

    #[test]
    fn failed_query_is_an_alarm_and_unknown() {
        let first = Query::Failed(0xd401);
        assert_eq!(classify(&first, None), Class::Alarm);
        let text = rendered(&first, None);
        assert_eq!(text, "tick=1 kind=alarm call=2 buffer=0x1f00 size=0x200 file=0x0 query=failed result=0xd401\n");
        assert!(!text.contains("state=") && !text.contains("type="));
    }

    #[test]
    fn writable_stack_type_is_a_note() {
        let info = MemoryInfo { state: 0xb, ..heap() };
        assert_eq!(signature(&info), 0xb0000000000 | 0x300000000);
        assert_eq!(classify(&Query::Block(info), None), Class::Note(signature(&info)));
    }

    #[test]
    fn writable_heap_with_attributes_is_a_note() {
        let info = MemoryInfo { attributes: 1, ..heap() };
        assert_eq!(classify(&Query::Block(info), None), Class::Note(signature(&info)));
    }

    #[test]
    fn second_sample_rules() {
        let first = Query::Block(heap());
        let good = Query::Block(MemoryInfo { address: 0x2000, ..heap() });
        let bad = Query::Block(MemoryInfo { address: 0x2000, permission: 1, ..heap() });
        let odd_info = MemoryInfo { address: 0x2000, state: 0xb, ..heap() };
        let odd = Query::Block(odd_info);
        let failed = Query::Failed(0xd401);
        assert_eq!(classify(&first, Some(&good)), Class::Quiet);
        assert_eq!(classify(&first, Some(&bad)), Class::Alarm);
        assert!(rendered(&first, Some(&bad)).contains("covers=0 next=ok next_block=0x2000 next_size=0x1000 next_state=0x40005 next_type=0x5 next_perm=0x1 next_attr=0x0\n"));
        assert_eq!(classify(&first, Some(&failed)), Class::Alarm);
        assert!(rendered(&first, Some(&failed)).ends_with(" next=failed next_result=0xd401\n"));
        assert_eq!(classify(&first, Some(&odd)), Class::Note(signature(&odd_info)));
    }

    #[test]
    fn next_address_cases() {
        let first = Query::Block(heap());
        assert_eq!(next_address(&first, 0x1100, 0x100), None);
        assert_eq!(next_address(&first, 0x1f00, 0x200), Some(0x2000));
        assert_eq!(next_address(&first, 0x2000, 0x200), None);
        assert_eq!(next_address(&Query::Failed(1), 0x1f00, 0x200), None);
    }

    #[test]
    fn address_overflow_does_not_panic() {
        let info = MemoryInfo { address: u64::MAX - 2, size: 2, ..heap() };
        assert!(!covers(&info, u64::MAX - 1, 0x1000));
        let _ = next_address(&Query::Block(info), u64::MAX - 1, 0x1000);
    }

    #[test]
    fn claim_note_once_per_signature_and_stops_when_full() {
        let table: [AtomicU64; NOTE_MAX] = core::array::from_fn(|_| AtomicU64::new(0));
        for sig in 0..NOTE_MAX as u64 {
            assert!(claim_note(&table, sig));
            assert!(!claim_note(&table, sig));
        }
        assert!(!claim_note(&table, NOTE_MAX as u64));
    }

    #[test]
    fn admit_at_the_cap() {
        assert!(!admit(LOG_CAP - 10, 100, LOG_CAP));
        assert!(admit(LOG_CAP - 100, 100, LOG_CAP));
        assert!(!admit(u64::MAX, 1, LOG_CAP));
    }

    #[test]
    fn golden_alarm_line_for_the_2026_11_26_buffer() {
        let first = Query::Block(MemoryInfo { address: 0x27b7440000, size: 0x20000, state: 5, attributes: 1, permission: 0, ipc: 0, device: 0, padding: 0 });
        let mut out = [0; LINE_MAX];
        let n = line(&mut out, "alarm", 123456789, 42, 0x27b7440000, 0x15eb0, 0x2a3f29eb71, &first, None);
        assert_eq!(&out[..n], b"tick=123456789 kind=alarm call=42 buffer=0x27b7440000 size=0x15eb0 file=0x2a3f29eb71 query=ok block=0x27b7440000 block_size=0x20000 state=0x5 type=0x5 perm=0x0 attr=0x1 ipc=0 device=0 covers=1\n");
    }

    #[test]
    fn golden_two_block_line() {
        let first = Query::Block(heap());
        let next = Query::Block(MemoryInfo { address: 0x2000, state: 0xb, ..heap() });
        assert_eq!(rendered(&first, Some(&next)), "tick=1 kind=alarm call=2 buffer=0x1f00 size=0x200 file=0x0 query=ok block=0x1000 block_size=0x1000 state=0x40005 type=0x5 perm=0x3 attr=0x0 ipc=0 device=0 covers=0 next=ok next_block=0x2000 next_size=0x1000 next_state=0xb next_type=0xb next_perm=0x3 next_attr=0x0\n");
    }

    #[test]
    fn golden_init_line() {
        let mut out = [0; LINE_MAX];
        let n = init_line(&mut out, 123, "4.1.1-inflate-diag", 99);
        assert_eq!(&out[..n], b"tick=123 init version=4.1.1-inflate-diag offset=99 cap=65536 tick_hz=19200000\n");
    }

    #[test]
    fn golden_stats_line() {
        let mut out = [0; LINE_MAX];
        let s = Stats { files: 1, calls: 1024, queries: 1026, alarms: 3, notes: 4, skipped: 5, query_ticks: 6, observe_ticks: 7 };
        let n = stats_line(&mut out, 123, &s);
        assert_eq!(&out[..n], b"tick=123 stats files=1 calls=1024 queries=1026 alarms=3 notes=4 skipped=5 query_ticks=6 observe_ticks=7 tick_hz=19200000\n");
    }

    #[test]
    fn stats_due_at_powers_of_two_from_1024() {
        for n in [0, 1, 1023, 1025, 3000] { assert!(!stats_due(n)); }
        for n in [1024, 2048, 65536] { assert!(stats_due(n)); }
    }

    #[test]
    fn widest_line_fits_without_truncation() {
        let info = MemoryInfo { address: u64::MAX, size: u64::MAX, state: u32::MAX, attributes: u32::MAX, permission: u32::MAX, ipc: u32::MAX, device: u32::MAX, padding: u32::MAX };
        let q = Query::Block(info);
        let mut out = [0; LINE_MAX];
        let n = line(&mut out, "alarm", u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX, &q, Some(&q));
        assert_eq!(n, 448);
        assert!(n <= LINE_MAX);
        assert!(!String::from_utf8_lossy(&out[..n]).contains("trunc=1"));
    }

    #[test]
    fn short_buffer_marks_truncation_and_keeps_whole_fields() {
        let first = Query::Block(heap());
        let mut out = [0; 96];
        let n = line(&mut out, "alarm", 123456789, 42, 0x27b7440000, 0x15eb0, 0x2a3f29eb71, &first, None);
        let text = core::str::from_utf8(&out[..n]).unwrap();
        assert!(n <= 96 && text.ends_with(" trunc=1\n"));
        for field in text.trim_end().split(' ') {
            let (key, value) = field.split_once('=').unwrap();
            assert!(!key.is_empty() && !value.is_empty());
        }
        assert!(text.starts_with("tick=123456789 kind=alarm call=42 buffer=0x27b7440000 size=0x15eb0 "));
    }
}
