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

pub const TYPE_HEAP: u32 = 5;
pub const PERM_RW: u32 = 3;
pub const MAX_LINES: u32 = 64;
pub const LOG_CAP: u64 = 64 * 1024;

pub fn plain(_: &MemoryInfo, _: u64) -> bool {
    false
}

pub fn covers(_: &MemoryInfo, _: u64, _: u64) -> bool {
    false
}

pub fn next_address(_: &Query, _: u64, _: u64) -> Option<u64> {
    None
}

pub fn reportable(_: &Query, _: Option<&Query>, _: u64, _: u64) -> bool {
    false
}

pub fn line(_: u64, _: u64, _: u64, _: u64, _: u64, _: &Query, _: Option<&Query>) -> String {
    String::new()
}

pub fn stats_line(_: u64, _: u64, _: u64, _: u64, _: u64) -> String {
    String::new()
}

pub fn stats_due(_: u64) -> bool {
    false
}

pub fn append(_: &std::path::Path, _: &str, _: u64) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heap() -> MemoryInfo {
        MemoryInfo {
            address: 0x1000,
            size: 0x1000,
            state: 0x00040005,
            attributes: 0,
            permission: 3,
            ..MemoryInfo::default()
        }
    }

    #[test]
    fn plain_heap_block_is_not_reported() {
        let info = heap();
        let first = Query::Block(info);
        assert!(plain(&info, 0x1100));
        assert!(covers(&info, 0x1100, 0x500));
        assert!(!reportable(&first, None, 0x1100, 0x500));
        assert_eq!(next_address(&first, 0x1100, 0x500), None);
    }

    #[test]
    fn locked_heap_is_reported() {
        let info = MemoryInfo { permission: 0, attributes: 1, ..heap() };
        let first = Query::Block(info);
        assert!(reportable(&first, None, 0x1100, 0x500));
        assert!(line(1, 2, 0x1100, 0x500, 0, &first, None).contains("type=0x5 perm=0x0 attr=0x1"));
    }

    #[test]
    fn free_block_is_reported() {
        let first = Query::Block(MemoryInfo { state: 0, permission: 0, ..heap() });
        assert!(reportable(&first, None, 0x1100, 0x500));
    }

    #[test]
    fn stack_or_code_type_is_reported() {
        for (state, permission) in [(0xb, 3), (3, 5)] {
            let first = Query::Block(MemoryInfo { state, permission, ..heap() });
            assert!(reportable(&first, None, 0x1100, 0x500));
        }
    }

    #[test]
    fn failed_query_is_unknown() {
        let first = Query::Failed(0xd401);
        assert!(reportable(&first, None, 0x1100, 0x500));
        let result = line(1, 2, 0x1100, 0x500, 0, &first, None);
        assert_eq!(result, "tick=1 call=2 buffer=0x1100 size=0x500 file=0x0 query=failed result=0xd401\n");
        assert!(!result.contains("state="));
        assert!(!result.contains("type="));
    }

    #[test]
    fn block_ending_inside_the_buffer_takes_a_second_sample() {
        let first = Query::Block(heap());
        let good = Query::Block(MemoryInfo { address: 0x2000, ..heap() });
        let bad = Query::Block(MemoryInfo { address: 0x2000, state: 0xb, ..heap() });
        let failed = Query::Failed(0xd401);
        assert_eq!(next_address(&first, 0x1f00, 0x200), Some(0x2000));
        assert!(!reportable(&first, Some(&good), 0x1f00, 0x200));
        assert!(reportable(&first, Some(&bad), 0x1f00, 0x200));
        let text = line(1, 2, 0x1f00, 0x200, 0, &first, Some(&bad));
        assert!(text.contains("covers=0 next=ok next_block=0x2000 next_state=0xb next_type=0xb next_perm=0x3 next_attr=0x0\n"));
        assert!(reportable(&first, Some(&failed), 0x1f00, 0x200));
        assert!(line(1, 2, 0x1f00, 0x200, 0, &first, Some(&failed)).ends_with(" next=failed next_result=0xd401\n"));
    }

    #[test]
    fn address_overflow_does_not_panic() {
        let address = u64::MAX - 1;
        let info = MemoryInfo { address: u64::MAX - 2, size: 2, ..heap() };
        let first = Query::Block(info);
        assert!(!covers(&info, address, 0x1000));
        let _ = next_address(&first, address, 0x1000);
        let _ = reportable(&first, None, address, 0x1000);
    }

    #[test]
    fn golden_line_for_the_2026_11_26_buffer() {
        let first = Query::Block(MemoryInfo {
            address: 0x27b7440000,
            size: 0x20000,
            state: 0x5,
            attributes: 1,
            permission: 0,
            ipc: 0,
            device: 0,
            padding: 0,
        });
        assert_eq!(
            line(123456789, 42, 0x27b7440000, 0x15eb0, 0x2a3f29eb71, &first, None),
            "tick=123456789 call=42 buffer=0x27b7440000 size=0x15eb0 file=0x2a3f29eb71 query=ok block=0x27b7440000 block_size=0x20000 state=0x5 type=0x5 perm=0x0 attr=0x1 ipc=0 device=0 covers=1\n"
        );
    }

    #[test]
    fn golden_stats_line() {
        assert_eq!(
            stats_line(123, 1024, 456, 789, 12),
            "tick=123 stats calls=1024 reported=12 query_ticks=456 observe_ticks=789 tick_hz=19200000\n"
        );
    }

    #[test]
    fn stats_due_at_powers_of_two_from_1024() {
        for calls in [1, 1023, 1025, 3000] {
            assert!(!stats_due(calls));
        }
        for calls in [1024, 2048, 65536] {
            assert!(stats_due(calls));
        }
    }

    #[test]
    fn line_is_bounded() {
        let info = MemoryInfo {
            address: u64::MAX,
            size: u64::MAX,
            state: u32::MAX,
            attributes: u32::MAX,
            permission: u32::MAX,
            ipc: u32::MAX,
            device: u32::MAX,
            padding: u32::MAX,
        };
        let first = Query::Block(info);
        let second = Query::Block(info);
        let result = line(u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX, &first, Some(&second));
        assert!(result.len() <= 320);
        assert!(result.ends_with('\n'));
    }

    #[test]
    fn append_stops_at_the_cap() {
        let root = std::env::temp_dir().join(format!("arcrop-bufstate-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("state.log");
        assert!(append(&path, "a\n", 4));
        assert!(append(&path, "b\n", 4));
        assert!(!append(&path, "c\n", 4));
        assert_eq!(std::fs::read(&path).unwrap(), b"a\nb\n");
        std::fs::write(&path, vec![b'x'; LOG_CAP as usize]).unwrap();
        assert!(!append(&path, "not-appended\n", LOG_CAP));
        assert_eq!(std::fs::metadata(&path).unwrap().len(), LOG_CAP);
        let _ = std::fs::remove_dir_all(root);
    }
}
