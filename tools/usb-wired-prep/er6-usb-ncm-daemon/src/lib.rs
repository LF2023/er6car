#![forbid(unsafe_code)]

mod arbiter;
mod sequence;
mod watcher;

#[cfg(test)]
mod tests;

pub use arbiter::{Action, Event, State, TransportArbiter};
pub use sequence::{ControlTransfer, PlanError, UsbSwitchSequence};
pub use watcher::{poll_wired_net, WiredNet};

fn protected_port(port: &str) -> bool {
    port == "5-1" || port.starts_with("5-1:") || port.starts_with("5-1.")
}
