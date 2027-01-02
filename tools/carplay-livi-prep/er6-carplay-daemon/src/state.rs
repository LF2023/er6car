use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Idle, HiCarBusyBackoff, Probing, Handshaking, Streaming, Reconnecting, Shutdown,
}

use State::*;

pub const EDGES: &[(State, State)] = &[
    (Idle, Probing), (Idle, HiCarBusyBackoff), (Idle, Shutdown),
    (HiCarBusyBackoff, Probing), (HiCarBusyBackoff, Shutdown),
    (Probing, Handshaking), (Probing, Reconnecting), (Probing, HiCarBusyBackoff),
    (Probing, Shutdown),
    (Handshaking, Streaming), (Handshaking, Reconnecting),
    (Handshaking, HiCarBusyBackoff), (Handshaking, Shutdown),
    (Streaming, Reconnecting), (Streaming, HiCarBusyBackoff), (Streaming, Shutdown),
    (Reconnecting, Probing), (Reconnecting, HiCarBusyBackoff), (Reconnecting, Shutdown),
];

#[derive(Debug, Clone, Copy)]
pub struct Transition {
    pub at_ms: u64,
    pub from: State,
    pub to: State,
}

pub struct Machine {
    state: State,
    now: u64,
    heartbeat: u64,
    timeout: u64,
    attempts: u32,
    retry: u64,
    history: VecDeque<Transition>,
}

impl Machine {
    pub fn new(timeout_ms: u64) -> Self {
        assert!(timeout_ms > 0);
        Self {
            state: Idle, now: 0, heartbeat: 0, timeout: timeout_ms, attempts: 0,
            retry: 0, history: VecDeque::with_capacity(64),
        }
    }

    pub fn state(&self) -> State { self.state }
    pub fn now(&self) -> u64 { self.now }
    pub fn history(&self) -> &VecDeque<Transition> { &self.history }
    pub fn retry_at(&self) -> u64 { self.retry }

    fn defer(&mut self) {
        let base = 250_u64 << self.attempts.min(7);
        let jitter = (self.now ^ u64::from(self.attempts) * 73) % 101;
        self.retry = self.now.saturating_add((base + jitter).min(30000));
        self.attempts = self.attempts.saturating_add(1);
    }

    pub fn transition(&mut self, to: State) -> Result<(), &'static str> {
        if !EDGES.contains(&(self.state, to)) {
            return Err("illegal transition");
        }
        if to == Probing && self.now < self.retry {
            return Err("retry pending");
        }
        if self.history.len() == 64 {
            self.history.pop_front();
        }
        self.history.push_back(Transition { at_ms: self.now, from: self.state, to });
        self.state = to;
        match to {
            Reconnecting | HiCarBusyBackoff => self.defer(),
            Streaming => {
                self.heartbeat = self.now;
                self.attempts = 0;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn heartbeat(&mut self) {
        if self.state == Streaming {
            self.heartbeat = self.now;
        }
    }

    // The caller checks ownership before allowing a probe.
    pub fn admission(&mut self, busy: bool) -> Result<(), &'static str> {
        if self.state == Shutdown { return Err("stopped"); }
        if busy {
            if self.state != HiCarBusyBackoff {
                self.transition(HiCarBusyBackoff)?;
            } else if self.now >= self.retry {
                self.defer();
            }
        } else if matches!(self.state, Idle | HiCarBusyBackoff | Reconnecting)
            && self.now >= self.retry
        {
            self.transition(Probing)?;
        }
        Ok(())
    }

    pub fn tick(&mut self, at_ms: u64) -> Result<(), &'static str> {
        if at_ms < self.now { return Err("clock regression"); }
        self.now = at_ms;
        if self.state == Streaming && self.now - self.heartbeat >= self.timeout {
            self.transition(Reconnecting)?;
        }
        Ok(())
    }
}
