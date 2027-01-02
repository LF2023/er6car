//! One shared arbiter for the display and ALSA as a single resource.
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    HiCar,
    CarPlay,
}

#[derive(Clone, Default, Debug)]
pub struct ExternalProjectionLock(Arc<Mutex<Option<Projection>>>);

impl ExternalProjectionLock {
    pub fn owner(&self) -> Option<Projection> {
        *self.0.lock().expect("projection lock poisoned")
    }

    fn claim(&self, requested: Projection) -> Result<Lease, Error> {
        let mut owner = self.0.lock().expect("projection lock poisoned");
        if let Some(active) = *owner {
            return Err(Error::Busy(active));
        }
        *owner = Some(requested);
        Ok(Lease(self.clone()))
    }

    /// Keep the returned lease for the entire external HiCar session.
    pub fn claim_hicar(&self) -> Result<Lease, Error> {
        self.claim(Projection::HiCar)
    }
}

#[must_use = "dropping the lease releases both resources"]
#[derive(Debug)]
pub struct Lease(ExternalProjectionLock);

impl Drop for Lease {
    fn drop(&mut self) {
        let lock = &self.0;
        *lock.0.lock().expect("projection lock poisoned") = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    DongleAttached,
    Negotiating,
    Streaming,
    Paused,
    FaultCooldown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Attach,
    Negotiate,
    Ready,
    Pause,
    Resume,
    Fault,
    Retry,
    Detach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Busy(Projection),
    InvalidTransition,
    ClockReversed,
    CoolingDown(u64),
}

pub struct Session {
    lock: ExternalProjectionLock,
    lease: Option<Lease>,
    state: State,
    last_ms: u64,
    fault_ms: u64,
    delay_ms: u64,
}

impl Session {
    pub fn new(lock: ExternalProjectionLock) -> Self {
        Self {
            lock,
            lease: None,
            state: State::Idle,
            last_ms: 0,
            fault_ms: 0,
            delay_ms: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Supply monotonic milliseconds. Retry returns to attached, requiring a fresh claim.
    pub fn step(&mut self, event: Event, now_ms: u64) -> Result<State, Error> {
        use Event::*;
        use State::*;
        if now_ms < self.last_ms {
            return Err(Error::ClockReversed);
        }
        self.last_ms = now_ms;
        self.state = match (self.state, event) {
            (_, Detach) => {
                self.lease = None;
                self.delay_ms = 0;
                Idle
            }
            (Idle, Attach) => DongleAttached,
            (DongleAttached, Negotiate) => {
                self.lease = Some(self.lock.claim(Projection::CarPlay)?);
                Negotiating
            }
            (Negotiating, Ready) => Streaming,
            (Streaming, Pause) => Paused,
            (Paused, Resume) => Streaming,
            (DongleAttached | Negotiating | Streaming | Paused, Fault) => {
                self.lease = None;
                self.fault_ms = now_ms;
                self.delay_ms = (self.delay_ms * 2).clamp(500, 30_000);
                FaultCooldown
            }
            (FaultCooldown, Retry) => {
                let elapsed = now_ms - self.fault_ms;
                if elapsed < self.delay_ms {
                    return Err(Error::CoolingDown(self.delay_ms - elapsed));
                }
                DongleAttached
            }
            _ => return Err(Error::InvalidTransition),
        };
        debug_assert_eq!(
            self.lease.is_some(),
            matches!(self.state, Negotiating | Streaming | Paused)
        );
        Ok(self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::{Event::*, State::*, *};

    fn attached(lock: &ExternalProjectionLock) -> Session {
        let mut s = Session::new(lock.clone());
        assert_eq!(s.step(Attach, 0), Ok(DongleAttached));
        s
    }

    #[test]
    fn hicar_blocks_claim_until_release() {
        let lock = ExternalProjectionLock::default();
        let hicar = lock.claim_hicar().unwrap();
        let mut s = attached(&lock);
        assert_eq!(s.step(Negotiate, 1), Err(Error::Busy(Projection::HiCar)));
        assert_eq!(s.state(), DongleAttached);
        assert_eq!(lock.owner(), Some(Projection::HiCar));
        drop(hicar);
        assert_eq!(s.step(Negotiate, 2), Ok(Negotiating));
    }

    #[test]
    fn pause_keeps_exclusive_lease() {
        let lock = ExternalProjectionLock::default();
        let mut s = attached(&lock);
        s.step(Negotiate, 0).unwrap();
        assert_eq!(s.step(Ready, 1), Ok(Streaming));
        assert_eq!(s.step(Pause, 2), Ok(Paused));
        assert!(lock.claim_hicar().is_err());
        assert_eq!(s.step(Resume, 3), Ok(Streaming));
        assert_eq!(s.step(Detach, 4), Ok(Idle));
        assert_eq!(lock.owner(), None);
    }

    #[test]
    fn competing_session_and_drop() {
        let lock = ExternalProjectionLock::default();
        let mut a = attached(&lock);
        let mut b = attached(&lock);
        a.step(Negotiate, 0).unwrap();
        assert_eq!(b.step(Negotiate, 0), Err(Error::Busy(Projection::CarPlay)));
        drop(a);
        b.step(Negotiate, 1).unwrap();
    }

    #[test]
    fn invalid_events_and_backward_clock() {
        let mut s = attached(&ExternalProjectionLock::default());
        assert_eq!(s.step(Ready, 5), Err(Error::InvalidTransition));
        assert_eq!(s.step(Negotiate, 4), Err(Error::ClockReversed));
        assert_eq!(s.state(), DongleAttached);
    }

    #[test]
    fn fault_releases_and_retry_rechecks_owner() {
        let lock = ExternalProjectionLock::default();
        let mut s = attached(&lock);
        s.step(Negotiate, 0).unwrap();
        assert_eq!(s.step(Fault, 10), Ok(FaultCooldown));
        let _hicar = lock.claim_hicar().unwrap();
        assert_eq!(s.step(Retry, 509), Err(Error::CoolingDown(1)));
        assert_eq!(s.step(Retry, 510), Ok(DongleAttached));
        assert_eq!(s.step(Negotiate, 510), Err(Error::Busy(Projection::HiCar)));
    }

    #[test]
    fn backoff_caps_and_detach_resets() {
        let mut s = attached(&ExternalProjectionLock::default());
        let mut t = 0;
        for delay in [500, 1000, 2000, 4000, 8000, 16000, 30000, 30000] {
            s.step(Fault, t).unwrap();
            assert_eq!(s.step(Retry, t), Err(Error::CoolingDown(delay)));
            t += delay;
            s.step(Retry, t).unwrap();
        }
        s.step(Detach, t).unwrap();
        s.step(Attach, t).unwrap();
        s.step(Fault, t).unwrap();
        assert_eq!(s.step(Retry, t), Err(Error::CoolingDown(500)));
    }
}
