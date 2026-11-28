pub mod extensions;
pub mod lookup;

pub mod addition;
// pub mod config;
#[cfg(all(target_os = "switch", feature = "inflate-diag"))]
mod bufstate;
#[cfg(all(target_os = "switch", feature = "inflate-diag"))]
mod bufdiag;
pub mod preprocess;
pub(crate) mod replace_error;
#[cfg(target_os = "switch")]
mod replace_error_log;
mod stream;
pub(crate) mod stock_chunk;
mod threads;
mod uncompressed;
pub mod unshare;

pub use extensions::*;

/// One line in `replace-errors.log` for a replacement that did not happen, whatever the logging settings are.
#[cfg(target_os = "switch")]
pub(crate) fn record_replace_failure(kind: replace_error::Kind, hash: u64, needed: u64, available: u64) {
    replace_error_log::record(kind, hash, needed, available);
}

#[cfg(not(target_os = "switch"))]
#[inline]
pub(crate) fn record_replace_failure(_kind: replace_error::Kind, _hash: u64, _needed: u64, _available: u64) {}

pub fn install() {
    stream::install();
    threads::install();
    uncompressed::install();
}
