pub mod extensions;
pub mod lookup;

pub mod addition;
// pub mod config;
#[cfg(all(target_os = "switch", feature = "inflate-diag"))]
mod bufstate;
#[cfg(all(target_os = "switch", feature = "inflate-diag"))]
mod bufdiag;
pub mod preprocess;
mod replace_error;
#[cfg(target_os = "switch")]
mod replace_error_log;
mod stream;
mod threads;
mod uncompressed;
pub mod unshare;

pub use extensions::*;

pub fn install() {
    stream::install();
    threads::install();
    uncompressed::install();
}
