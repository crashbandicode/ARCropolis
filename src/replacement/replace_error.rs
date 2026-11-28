pub const LINE_MAX: usize = 160;
pub const LOG_CAP: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    TooLong,
    ReadError,
    Lookup,
    NoBuffer,
    Other,
}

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

pub fn line(_out: &mut [u8; LINE_MAX], _tick: u64, _kind: Kind, _hash: u64, _needed: u64, _available: u64) -> usize {
    0
}

pub fn admit(_offset: u64, _len: u64, _cap: u64) -> bool {
    true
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
