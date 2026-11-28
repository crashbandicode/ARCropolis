#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
pub const LINE_MAX: usize = 160;
#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
pub const LOG_CAP: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    TooLong,
    ReadError,
    Lookup,
    NoBuffer,
    Other,
}

#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
impl Kind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::TooLong => "too_long",
            Self::ReadError => "read_error",
            Self::Lookup => "lookup",
            Self::NoBuffer => "no_buffer",
            Self::Other => "other",
        }
    }
}

#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
struct Cursor<'a> {
    out: &'a mut [u8],
    len: usize,
}

#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
impl core::fmt::Write for Cursor<'_> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(core::fmt::Error)?;
        self.out.get_mut(self.len..end).ok_or(core::fmt::Error)?.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// `tick=<decimal> replace_failed kind=<name> hash=0x<hex> needed=0x<hex> available=0x<hex>\n`; returns its length.
/// Every value fits `LINE_MAX` (the widest line is tested).
#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
pub fn line(out: &mut [u8; LINE_MAX], tick: u64, kind: Kind, hash: u64, needed: u64, available: u64) -> usize {
    use core::fmt::Write;
    let mut cursor = Cursor { out, len: 0 };
    let name = kind.name();
    match writeln!(cursor, "tick={tick} replace_failed kind={name} hash={hash:#x} needed={needed:#x} available={available:#x}") {
        Ok(()) => cursor.len,
        Err(_) => 0,
    }
}

/// Whether `len` more bytes still fit under `cap` at `offset`.
#[cfg(any(target_os = "switch", test, arcrop_host_harness))]
pub fn admit(offset: u64, len: u64, cap: u64) -> bool {
    offset.checked_add(len).is_some_and(|end| end <= cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_line_reads_as_documented() {
        let mut out = [0; LINE_MAX];
        let n = line(&mut out, 12, Kind::TooLong, 0x2f26ff8cc2, 0x41068, 0x35068);
        assert_eq!(&out[..n], b"tick=12 replace_failed kind=too_long hash=0x2f26ff8cc2 needed=0x41068 available=0x35068\n");
        let kinds = [Kind::TooLong, Kind::ReadError, Kind::Lookup, Kind::NoBuffer, Kind::Other];
        for (i, kind) in kinds.iter().enumerate() {
            assert!(kinds[..i].iter().all(|other| kind.name() != other.name()));
            let n = line(&mut out, u64::MAX, *kind, u64::MAX, u64::MAX, u64::MAX);
            assert!(n > 0 && n <= LINE_MAX);
            assert_eq!(out[n - 1], b'\n');
        }
    }

    #[test]
    fn the_file_stops_at_its_cap() {
        assert!(admit(0, 10, 10));
        assert!(!admit(1, 10, 10));
        assert!(!admit(u64::MAX, 1, LOG_CAP));
        assert!(admit(LOG_CAP - 1, 1, LOG_CAP));
    }
}
