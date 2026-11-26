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

pub fn signature(info: &MemoryInfo) -> u64 {
    ((info.state & 0xff) as u64) << 40 | ((info.permission & 0xff) as u64) << 32 | info.attributes as u64
}

pub fn covers(info: &MemoryInfo, address: u64, len: u64) -> bool {
    match (info.address.checked_add(info.size), address.checked_add(len)) {
        (Some(block_end), Some(buffer_end)) => info.address <= address && address < block_end && buffer_end <= block_end,
        _ => false,
    }
}

pub fn next_address(first: &Query, address: u64, len: u64) -> Option<u64> {
    let Query::Block(info) = first else { return None };
    let block_end = info.address.checked_add(info.size)?;
    let buffer_end = address.checked_add(len)?;
    (info.address <= address && address < block_end && block_end < buffer_end).then_some(block_end)
}

pub fn classify(first: &Query, second: Option<&Query>) -> Class {
    let mut note = None;
    for sample in [Some(first), second].iter().copied().flatten() {
        let Query::Block(info) = sample else { return Class::Alarm };
        let kind = info.state & 0xff;
        if kind == TYPE_FREE || info.permission & PERM_RW != PERM_RW {
            return Class::Alarm;
        }
        if note.is_none() && (kind != TYPE_HEAP || info.attributes != 0) {
            note = Some(signature(info));
        }
    }
    note.map_or(Class::Quiet, Class::Note)
}

pub fn claim_note(table: &[core::sync::atomic::AtomicU64], sig: u64) -> bool {
    use core::sync::atomic::Ordering::Relaxed;
    let Some(value) = sig.checked_add(1) else { return false };
    for slot in table {
        match slot.compare_exchange(0, value, Relaxed, Relaxed) {
            Ok(_) => return true,
            Err(existing) if existing == value => return false,
            Err(_) => {}
        }
    }
    false
}

pub fn admit(offset: u64, len: u64, cap: u64) -> bool {
    offset.checked_add(len).is_some_and(|end| end <= cap)
}

trait Fields {
    fn field(&mut self, args: core::fmt::Arguments<'_>);
}

struct Counter(usize);

impl core::fmt::Write for Counter {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        self.0 = self.0.saturating_add(text.len());
        Ok(())
    }
}

impl Fields for Counter {
    fn field(&mut self, args: core::fmt::Arguments<'_>) {
        let _ = core::fmt::write(self, args);
    }
}

struct Output<'a> {
    out: &'a mut [u8],
    pos: usize,
    limit: usize,
    truncated: bool,
}

impl core::fmt::Write for Output<'_> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let end = self.pos.checked_add(text.len()).ok_or(core::fmt::Error)?;
        if end > self.limit {
            return Err(core::fmt::Error);
        }
        let target = self.out.get_mut(self.pos..end).ok_or(core::fmt::Error)?;
        target.copy_from_slice(text.as_bytes());
        self.pos = end;
        Ok(())
    }
}

impl Fields for Output<'_> {
    fn field(&mut self, args: core::fmt::Arguments<'_>) {
        if self.truncated {
            return;
        }
        let start = self.pos;
        if core::fmt::write(self, args).is_err() {
            self.pos = start;
            self.truncated = true;
        }
    }
}

impl Output<'_> {
    fn finish(&mut self) -> usize {
        let suffix: &[u8] = if self.truncated { b" trunc=1\n" } else { b"\n" };
        if let Some(end) = self.pos.checked_add(suffix.len()) {
            if let Some(target) = self.out.get_mut(self.pos..end) {
                target.copy_from_slice(suffix);
                return end;
            }
        }
        0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Line<'a> {
    pub kind: &'a str,
    pub tick: u64,
    pub call: u64,
    pub address: u64,
    pub len: u64,
    pub last_file: u64,
    pub first: &'a Query,
    pub second: Option<&'a Query>,
    pub dropped: u64,
}

fn write_line<F: Fields>(dest: &mut F, args: &Line<'_>) {
    let Line { kind, tick, call, address, len, last_file, first, second, dropped } = *args;
    dest.field(format_args!("tick={}", tick));
    dest.field(format_args!(" kind={}", kind));
    dest.field(format_args!(" call={}", call));
    dest.field(format_args!(" buffer=0x{:x}", address));
    dest.field(format_args!(" size=0x{:x}", len));
    dest.field(format_args!(" last_file=0x{:x}", last_file));
    match first {
        Query::Failed(result) => {
            dest.field(format_args!(" query=failed"));
            dest.field(format_args!(" result=0x{:x}", result));
        }
        Query::Block(info) => {
            dest.field(format_args!(" query=ok"));
            dest.field(format_args!(" block=0x{:x}", info.address));
            dest.field(format_args!(" block_size=0x{:x}", info.size));
            dest.field(format_args!(" state=0x{:x}", info.state));
            dest.field(format_args!(" type=0x{:x}", info.state & 0xff));
            dest.field(format_args!(" perm=0x{:x}", info.permission));
            dest.field(format_args!(" attr=0x{:x}", info.attributes));
            dest.field(format_args!(" ipc={}", info.ipc));
            dest.field(format_args!(" device={}", info.device));
            dest.field(format_args!(" covers={}", u8::from(covers(info, address, len))));
            match second {
                Some(Query::Failed(result)) => {
                    dest.field(format_args!(" next=failed"));
                    dest.field(format_args!(" next_result=0x{:x}", result));
                }
                Some(Query::Block(next)) => {
                    dest.field(format_args!(" next=ok"));
                    dest.field(format_args!(" next_block=0x{:x}", next.address));
                    dest.field(format_args!(" next_size=0x{:x}", next.size));
                    dest.field(format_args!(" next_state=0x{:x}", next.state));
                    dest.field(format_args!(" next_type=0x{:x}", next.state & 0xff));
                    dest.field(format_args!(" next_perm=0x{:x}", next.permission));
                    dest.field(format_args!(" next_attr=0x{:x}", next.attributes));
                }
                None => {}
            }
        }
    }
    dest.field(format_args!(" dropped={}", dropped));
}

pub fn line(out: &mut [u8], args: &Line<'_>) -> usize {
    let mut count = Counter(0);
    write_line(&mut count, args);
    let reserve = if count.0.saturating_add(1) > out.len() { 9 } else { 1 };
    let mut dest = Output { limit: out.len().saturating_sub(reserve), out, pos: 0, truncated: false };
    write_line(&mut dest, args);
    dest.finish()
}

fn write_init<F: Fields>(dest: &mut F, tick: u64, version: &str, offset: u64) {
    dest.field(format_args!("tick={}", tick));
    dest.field(format_args!(" init"));
    dest.field(format_args!(" version={}", version));
    dest.field(format_args!(" offset={}", offset));
    dest.field(format_args!(" cap=65536"));
    dest.field(format_args!(" tick_hz=19200000"));
}

pub fn init_line(out: &mut [u8], tick: u64, version: &str, offset: u64) -> usize {
    let mut count = Counter(0);
    write_init(&mut count, tick, version, offset);
    let reserve = if count.0.saturating_add(1) > out.len() { 9 } else { 1 };
    let mut dest = Output { limit: out.len().saturating_sub(reserve), out, pos: 0, truncated: false };
    write_init(&mut dest, tick, version, offset);
    dest.finish()
}

fn write_stats<F: Fields>(dest: &mut F, tick: u64, s: &Stats) {
    dest.field(format_args!("tick={}", tick));
    dest.field(format_args!(" stats"));
    dest.field(format_args!(" files={}", s.files));
    dest.field(format_args!(" calls={}", s.calls));
    dest.field(format_args!(" queries={}", s.queries));
    dest.field(format_args!(" alarms={}", s.alarms));
    dest.field(format_args!(" notes={}", s.notes));
    dest.field(format_args!(" dropped={}", s.dropped));
    dest.field(format_args!(" query_ticks={}", s.query_ticks));
    dest.field(format_args!(" observe_ticks={}", s.observe_ticks));
    dest.field(format_args!(" tick_hz=19200000"));
}

pub fn stats_line(out: &mut [u8], tick: u64, s: &Stats) -> usize {
    let mut count = Counter(0);
    write_stats(&mut count, tick, s);
    let reserve = if count.0.saturating_add(1) > out.len() { 9 } else { 1 };
    let mut dest = Output { limit: out.len().saturating_sub(reserve), out, pos: 0, truncated: false };
    write_stats(&mut dest, tick, s);
    dest.finish()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub files: u64,
    pub calls: u64,
    pub queries: u64,
    pub alarms: u64,
    pub notes: u64,
    pub dropped: u64,
    pub query_ticks: u64,
    pub observe_ticks: u64,
}

pub fn stats_due(calls: u64) -> bool {
    calls >= 1024 && calls.is_power_of_two()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicU64;

    fn heap() -> MemoryInfo {
        MemoryInfo { address: 0x1000, size: 0x1000, state: 0x0004_0005, permission: 3, ..MemoryInfo::default() }
    }

    fn rendered(first: &Query, second: Option<&Query>) -> String {
        let mut out = [0u8; LINE_MAX];
        let args = Line { kind: "alarm", tick: 1, call: 2, address: 0x1f00, len: 0x200, last_file: 0, first, second, dropped: 0 };
        let n = line(&mut out, &args);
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
        assert_eq!(text, "tick=1 kind=alarm call=2 buffer=0x1f00 size=0x200 last_file=0x0 query=failed result=0xd401 dropped=0\n");
        assert!(!text.contains("state=") && !text.contains("type="));
    }

    #[test]
    fn writable_stack_type_is_a_note() {
        let info = MemoryInfo { state: 0xb, ..heap() };
        assert_eq!(signature(&info), 0x0b00_0000_0000 | 0x0003_0000_0000);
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
        assert!(rendered(&first, Some(&bad)).contains("covers=0 next=ok next_block=0x2000 next_size=0x1000 next_state=0x40005 next_type=0x5 next_perm=0x1 next_attr=0x0 dropped=0\n"));
        assert_eq!(classify(&first, Some(&failed)), Class::Alarm);
        assert!(rendered(&first, Some(&failed)).ends_with(" next=failed next_result=0xd401 dropped=0\n"));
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
        let args = Line { kind: "alarm", tick: 123456789, call: 42, address: 0x27b7440000, len: 0x15eb0, last_file: 0x2a3f29eb71, first: &first, second: None, dropped: 0 };
        let n = line(&mut out, &args);
        assert_eq!(&out[..n], b"tick=123456789 kind=alarm call=42 buffer=0x27b7440000 size=0x15eb0 last_file=0x2a3f29eb71 query=ok block=0x27b7440000 block_size=0x20000 state=0x5 type=0x5 perm=0x0 attr=0x1 ipc=0 device=0 covers=1 dropped=0\n");
    }

    #[test]
    fn golden_two_block_line() {
        let first = Query::Block(heap());
        let next = Query::Block(MemoryInfo { address: 0x2000, state: 0xb, ..heap() });
        assert_eq!(rendered(&first, Some(&next)), "tick=1 kind=alarm call=2 buffer=0x1f00 size=0x200 last_file=0x0 query=ok block=0x1000 block_size=0x1000 state=0x40005 type=0x5 perm=0x3 attr=0x0 ipc=0 device=0 covers=0 next=ok next_block=0x2000 next_size=0x1000 next_state=0xb next_type=0xb next_perm=0x3 next_attr=0x0 dropped=0\n");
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
        let s = Stats { files: 1, calls: 1024, queries: 1026, alarms: 3, notes: 4, dropped: 5, query_ticks: 6, observe_ticks: 7 };
        let n = stats_line(&mut out, 123, &s);
        assert_eq!(&out[..n], b"tick=123 stats files=1 calls=1024 queries=1026 alarms=3 notes=4 dropped=5 query_ticks=6 observe_ticks=7 tick_hz=19200000\n");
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
        let args = Line { kind: "alarm", tick: u64::MAX, call: u64::MAX, address: u64::MAX, len: u64::MAX, last_file: u64::MAX, first: &q, second: Some(&q), dropped: u64::MAX };
        let n = line(&mut out, &args);
        assert_eq!(n, 482);
        assert!(n <= LINE_MAX);
        assert!(!String::from_utf8_lossy(&out[..n]).contains("trunc=1"));
    }

    #[test]
    fn short_buffer_marks_truncation_and_keeps_whole_fields() {
        let first = Query::Block(heap());
        let mut out = [0; 96];
        let args = Line { kind: "alarm", tick: 123456789, call: 42, address: 0x27b7440000, len: 0x15eb0, last_file: 0x2a3f29eb71, first: &first, second: None, dropped: 0 };
        let n = line(&mut out, &args);
        let text = core::str::from_utf8(&out[..n]).unwrap();
        assert!(n <= 96 && text.ends_with(" trunc=1\n"));
        for field in text.trim_end().split(' ') {
            let (key, value) = field.split_once('=').unwrap();
            assert!(!key.is_empty() && !value.is_empty());
        }
        assert!(text.starts_with("tick=123456789 kind=alarm call=42 buffer=0x27b7440000 size=0x15eb0 "));
    }

    #[test]
    fn dropped_count_is_the_last_field() {
        let failed = Query::Failed(0xd401);
        let first = Query::Block(heap());
        let second = Query::Block(MemoryInfo { address: 0x2000, ..heap() });
        let mut out = [0; LINE_MAX];
        for (sample, next) in [(&failed, None), (&first, Some(&second))] {
            let args = Line { kind: "alarm", tick: 1, call: 2, address: 0x1f00, len: 0x200, last_file: 0, first: sample, second: next, dropped: 7 };
            let n = line(&mut out, &args);
            assert!(out[..n].ends_with(b" dropped=7\n"));
        }
    }
}
