use crate::{protected_port, WiredNet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    WirelessActive,
    WiredNegotiating,
    WiredActive,
    FaultCooldown,
}

#[derive(Debug, Clone, Copy)]
pub enum Event<'a> {
    Plug { vid: u16, port: &'a str },
    Unplug { port: &'a str },
    WirelessRequested,
    WirelessDisconnected,
    Link(&'a WiredNet),
    SetupFailed,
    Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    StartWireless,
    StopWireless,
    StartWired,
    StopWired,
    PauseWirelessAdvertising,
    ResumeWirelessAdvertising,
}

#[derive(Debug)]
pub struct TransportArbiter {
    state: State,
    port: Option<String>,
    prefer_wired_preempt: bool,
    failures: u32,
    retry_at: u64,
}

impl Default for TransportArbiter {
    fn default() -> Self {
        Self::new(false)
    }
}

impl TransportArbiter {
    pub fn new(prefer_wired_preempt: bool) -> Self {
        Self {
            state: State::Idle,
            port: None,
            prefer_wired_preempt,
            failures: 0,
            retry_at: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn retry_at_ms(&self) -> Option<u64> {
        (self.state == State::FaultCooldown).then_some(self.retry_at)
    }

    // The caller supplies monotonic milliseconds and executes actions in order.
    pub fn handle(&mut self, event: Event<'_>, now_ms: u64) -> Vec<Action> {
        use Action::*;
        use Event::*;
        use State::*;
        match event {
            Plug { vid: 0x12d1, port }
                if self.port.is_none() && !port.is_empty() && !protected_port(port)
                    && port != "usb0" =>
            {
                self.port = Some(port.to_owned());
                if self.state == Idle {
                    self.state = WiredNegotiating;
                } else if self.state == WirelessActive && self.prefer_wired_preempt {
                    // Remain wireless until the transport acknowledges shutdown.
                    return vec![StopWireless];
                }
            }
            Unplug { port } if self.port.as_deref() == Some(port) => {
                self.port = None;
                self.failures = 0;
                self.retry_at = 0;
                if self.state != WirelessActive {
                    let active = self.state == WiredActive;
                    self.state = Idle;
                    if active {
                        return vec![StopWired, ResumeWirelessAdvertising];
                    }
                }
            }
            WirelessRequested if matches!(self.state, Idle | WiredNegotiating | FaultCooldown) => {
                self.state = WirelessActive;
                return vec![StartWireless];
            }
            WirelessDisconnected if self.state == WirelessActive => {
                self.state = if self.port.is_none() {
                    Idle
                } else if now_ms < self.retry_at {
                    FaultCooldown
                } else {
                    WiredNegotiating
                };
            }
            Link(net) if self.port.as_deref() == Some(net.port.as_str()) && net.is_ncm() => {
                if self.state == WiredNegotiating && net.ready() {
                    self.failures = 0;
                    self.retry_at = 0;
                    self.state = WiredActive;
                    return vec![PauseWirelessAdvertising, StartWired];
                }
                if self.state == WiredActive && !net.ready() {
                    self.failed(now_ms);
                    return vec![StopWired, ResumeWirelessAdvertising];
                }
            }
            SetupFailed if matches!(self.state, WiredNegotiating | WiredActive) => {
                let active = self.state == WiredActive;
                self.failed(now_ms);
                if active {
                    return vec![StopWired, ResumeWirelessAdvertising];
                }
            }
            Tick if self.state == FaultCooldown && now_ms >= self.retry_at => {
                self.state = WiredNegotiating;
            }
            _ => {}
        }
        Vec::new()
    }

    fn failed(&mut self, now_ms: u64) {
        self.failures = self.failures.saturating_add(1);
        if self.failures < 2 {
            self.state = State::WiredNegotiating;
        } else {
            let delay = (1000_u64 << (self.failures - 2).min(5)).min(30_000);
            self.retry_at = now_ms.saturating_add(delay);
            self.state = State::FaultCooldown;
        }
    }
}
