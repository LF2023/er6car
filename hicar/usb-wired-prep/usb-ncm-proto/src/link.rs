//! Supply monotonic milliseconds and observations from a single interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Detached,
    InterfaceDetected,
    LinkUp,
    Listening,
    Active,
}

use State::*;

#[derive(Debug)]
pub struct WiredLinkMachine {
    state: State,
    debounce_ms: u64,
    backoff_ms: u64,
    carrier_since: Option<u64>,
    failed_at: Option<u64>,
}

impl WiredLinkMachine {
    pub fn new(debounce_ms: u64, backoff_ms: u64) -> Self {
        Self { state: Detached, debounce_ms, backoff_ms, carrier_since: None, failed_at: None }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// None means detached. Repeated observations advance debounce and retry timers.
    pub fn observe(&mut self, now: u64, carrier: Option<bool>) -> State {
        if carrier != Some(true) {
            self.state = if carrier.is_some() { InterfaceDetected } else { Detached };
            self.carrier_since = None;
            self.failed_at = None;
        } else {
            if self.state == Detached {
                self.state = InterfaceDetected;
            }
            let start = *self.carrier_since.get_or_insert(now);
            let retry = self.failed_at.map_or(true, |t| now.saturating_sub(t) >= self.backoff_ms);
            if self.state == InterfaceDetected && retry && now.saturating_sub(start) >= self.debounce_ms {
                self.failed_at = None;
                self.state = LinkUp;
            }
        }
        self.state
    }

    /// Report successful bind/listen, never just an attempt.
    pub fn listening(&mut self) -> bool {
        if self.state != LinkUp {
            return false;
        }
        self.state = Listening;
        true
    }

    pub fn peer_ready(&mut self) -> bool {
        if self.state != Listening {
            return false;
        }
        self.state = Active;
        true
    }

    pub fn failure(&mut self, now: u64) {
        if matches!(self.state, LinkUp | Listening | Active) {
            self.failed_at = Some(now);
            self.state = InterfaceDetected;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_handshake() {
        let mut m = WiredLinkMachine::new(10, 100);
        assert_eq!(m.state(), Detached);
        assert!(!m.listening());
        assert_eq!(m.observe(0, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(9, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(10, Some(true)), LinkUp);
        assert!(!m.peer_ready());
        assert!(m.listening());
        assert_eq!(m.observe(11, Some(true)), Listening);
        assert!(m.peer_ready());
        assert_eq!(m.observe(12, Some(true)), Active);
        assert!(!m.peer_ready());
    }

    #[test]
    fn carrier_drop_requires_fresh_listener() {
        let mut m = WiredLinkMachine::new(5, 100);
        m.observe(0, Some(true));
        m.observe(5, Some(true));
        assert!(m.listening() && m.peer_ready());
        assert_eq!(m.observe(6, Some(false)), InterfaceDetected);
        assert!(!m.peer_ready());
        assert_eq!(m.observe(7, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(12, Some(true)), LinkUp);
        assert!(!m.peer_ready());
        assert!(m.listening() && m.peer_ready());
        assert_eq!(m.observe(13, None), Detached);
    }

    #[test]
    fn failure_waits_then_retries() {
        let mut m = WiredLinkMachine::new(0, 50);
        m.observe(1, Some(true));
        m.failure(2);
        assert!(!m.listening());
        assert_eq!(m.observe(51, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(52, Some(true)), LinkUp);
        assert!(m.listening());
        m.failure(53);
        assert_eq!(m.observe(54, None), Detached);
        assert_eq!(m.observe(55, Some(true)), LinkUp);
    }

    #[test]
    fn bouncing_carrier_and_clock_regression() {
        let mut m = WiredLinkMachine::new(10, 1);
        m.observe(0, Some(true));
        m.observe(9, Some(false));
        m.observe(10, Some(true));
        assert_eq!(m.observe(5, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(19, Some(true)), InterfaceDetected);
        assert_eq!(m.observe(20, Some(true)), LinkUp);
    }
}
