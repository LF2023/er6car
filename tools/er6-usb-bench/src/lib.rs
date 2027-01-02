#![forbid(unsafe_code)]

mod bench;
pub mod cli;
mod proto;
mod stats;

pub use bench::{client, selftest, server};
pub use stats::{Report, Stats};
