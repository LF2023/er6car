use crate::arbiter::Lease;
use crate::config::Config;
use crate::pipeline::{simulate, Engine, Fault, MockBackend, Touch, TOUCH_LIMIT};
use crate::state::{Machine, State, State::*};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

fn at(state: State) -> Machine {
    let mut m = Machine::new(6000);
    let path: &[State] = match state {
        Idle => &[],
        HiCarBusyBackoff => &[HiCarBusyBackoff],
        Probing => &[Probing],
        Handshaking => &[Probing, Handshaking],
        Streaming => &[Probing, Handshaking, Streaming],
        Reconnecting => &[Probing, Reconnecting],
        Shutdown => &[Shutdown],
    };
    for &s in path { m.transition(s).unwrap(); }
    m
}

#[test]
fn all_49_edges() {
    let states = [Idle, HiCarBusyBackoff, Probing, Handshaking, Streaming, Reconnecting, Shutdown];
    let matrix = [
        "0110001", "0010001", "0101011", "0100111", "0100011", "0110001", "0000000",
    ];
    for (i, from) in states.into_iter().enumerate() {
        for (j, to) in states.into_iter().enumerate() {
            let mut m = at(from);
            m.tick(m.retry_at()).unwrap();
            let n = m.history().len();
            let legal = matrix[i].as_bytes()[j] == b'1';
            assert_eq!(m.transition(to).is_ok(), legal, "{from:?} -> {to:?}");
            assert_eq!(m.state(), if legal { to } else { from });
            assert_eq!(m.history().len(), n + legal as usize);
        }
    }
}

#[test]
fn rejects_regression() {
    let mut m = at(Streaming);
    m.tick(100).unwrap();
    assert!(m.tick(99).is_err());
    assert_eq!(m.now(), 100);
}

#[test]
fn watchdog_boundary_and_recovery() {
    let mut m = at(Streaming);
    m.tick(5999).unwrap();
    assert_eq!(m.state(), Streaming);
    m.tick(6000).unwrap();
    assert_eq!(m.state(), Reconnecting);
    m.tick(m.retry_at()).unwrap();
    m.admission(false).unwrap();
    m.transition(Handshaking).unwrap();
    m.transition(Streaming).unwrap();
    assert_eq!(m.state(), Streaming);
}

#[test]
fn heartbeat_refreshes() {
    let mut m = at(Streaming);
    m.tick(5500).unwrap();
    m.heartbeat();
    m.tick(11499).unwrap();
    assert_eq!(m.state(), Streaming);
}

#[test]
fn backoff_cannot_be_skipped() {
    for s in [HiCarBusyBackoff, Reconnecting] {
        let mut m = at(s);
        assert!(m.transition(Probing).is_err());
        m.tick(m.retry_at() - 1).unwrap();
        m.admission(false).unwrap();
        assert_eq!(m.state(), s);
    }
}

#[test]
fn exponential_cap() {
    let mut m = at(HiCarBusyBackoff);
    for i in 0..16 {
        let delay = m.retry_at() - m.now();
        let base = (250_u64 << i).min(30000);
        assert!((base..=(base + 100).min(30000)).contains(&delay));
        m.tick(m.retry_at()).unwrap();
        m.admission(true).unwrap();
    }
}

#[test]
fn audit_overflow() {
    let mut m = at(Probing);
    for _ in 0..50 {
        m.transition(Reconnecting).unwrap();
        m.tick(m.retry_at()).unwrap();
        m.transition(Probing).unwrap();
    }
    assert_eq!(m.history().len(), 64);
    assert!(m.history().front().unwrap().at_ms > 0);
    assert_eq!(m.history().back().unwrap().at_ms, m.now());
}

#[test]
fn shutdown_terminal() { assert!(at(Shutdown).admission(false).is_err()); }

#[test]
fn default_profile() {
    let c = Config::default();
    assert!(c.dry_run && c.validate().is_ok());
    assert_eq!(c.timeout_ms, 6000);
}

#[test]
fn rejects_landscape() {
    assert!(Config { width: 1280, height: 960, ..Config::default() }.validate().is_err());
}

#[test]
fn rejects_fps() {
    assert!(Config { fps: 60, ..Config::default() }.validate().is_err());
}

#[test]
fn rejects_bars() {
    for top in [1200, u16::MAX] {
        assert!(Config { top, ..Config::default() }.validate().is_err());
    }
}

#[test]
fn rejects_interval() {
    for interval_ms in [0, u64::MAX] {
        assert!(Config { interval_ms, ..Config::default() }.validate().is_err());
    }
}

#[test]
fn rejects_timeout() {
    assert!(Config { timeout_ms: 1000, ..Config::default() }.validate().is_err());
}

#[test]
fn rejects_live() {
    assert!(Config { dry_run: false, ..Config::default() }.validate().is_err());
}

#[test]
fn rejects_parent_path() {
    assert!(Config { lock_path: "../bad.lock".into(), ..Config::default() }.validate().is_err());
}

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let id = ID.fetch_add(1, Ordering::Relaxed);
        let path = PathBuf::from(format!(".er6-test-{}-{id}.lock", std::process::id()));
        assert!(!path.exists());
        Self(path)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        if self.0.exists() { fs::remove_file(&self.0).unwrap(); }
    }
}

#[test]
fn atomic_exclusion_and_drop() {
    let p = Temp::new();
    let a = Lease::acquire(&p.0).unwrap().unwrap();
    assert!(a.owns().unwrap());
    assert!(Lease::acquire(&p.0).unwrap().is_none());
    drop(a);
    assert!(!p.0.exists());
}

#[test]
fn malformed_busy() {
    let p = Temp::new();
    for value in ["", "HiCar ?", "0", "CarPlay 42 more"] {
        fs::write(&p.0, value).unwrap();
        assert!(Lease::acquire(&p.0).unwrap().is_none());
        assert_eq!(fs::read_to_string(&p.0).unwrap(), value);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn stale_pid_recovery() {
    let p = Temp::new();
    fs::write(&p.0, "HiCar 4194304").unwrap();
    let a = Lease::acquire(&p.0).unwrap().unwrap();
    assert!(a.owns().unwrap());
}

#[cfg(unix)]
#[test]
fn replacement_survives_drop() {
    let p = Temp::new();
    let a = Lease::acquire(&p.0).unwrap().unwrap();
    fs::remove_file(&p.0).unwrap();
    fs::write(&p.0, "HiCar 1").unwrap();
    drop(a);
    assert_eq!(fs::read_to_string(&p.0).unwrap(), "HiCar 1");
}

#[test]
fn lost_lock_stops_streaming() {
    let p = Temp::new();
    let c = Config { lock_path: p.0.clone(), ..Config::default() };
    let mut e = Engine::new(c, MockBackend::default()).unwrap().with_lock();
    for ms in 0..3 { e.step(ms).unwrap(); }
    fs::remove_file(&p.0).unwrap();
    e.step(3).unwrap();
    assert_eq!(e.machine().state(), HiCarBusyBackoff);
    assert_eq!(e.backend.displayed, 0);
}

#[test]
fn live_hicar_then_release() {
    let p = Temp::new();
    let owner = format!("HiCar {}", std::process::id());
    fs::write(&p.0, &owner).unwrap();
    let c = Config { lock_path: p.0.clone(), ..Config::default() };
    let mut e = Engine::new(c, MockBackend::default()).unwrap().with_lock();
    e.step(0).unwrap();
    assert_eq!(e.machine().state(), HiCarBusyBackoff);
    assert_eq!(fs::read_to_string(&p.0).unwrap(), owner);
    fs::remove_file(&p.0).unwrap();
    e.step(249).unwrap();
    assert!(!p.0.exists());
    e.step(250).unwrap();
    assert_eq!(e.machine().state(), Probing);
    assert!(p.0.exists());
    e.shutdown().unwrap();
    assert!(!p.0.exists());
}

fn stream() -> Engine<MockBackend> {
    let mut e = Engine::new(Config::default(), MockBackend::default()).unwrap();
    for t in 0..3 { e.step(t).unwrap(); }
    assert_eq!(e.machine().state(), Streaming);
    e
}

#[test]
fn bad_magic_dropped() {
    let mut e = stream();
    e.backend.fault = Fault::BadMagic;
    e.step(3).unwrap();
    assert_eq!((e.stats.corrupt, e.backend.displayed), (1, 0));
    assert_eq!(e.backend.played, 1);
}

#[test]
fn audio_underrun() {
    let mut e = stream();
    e.backend.fault = Fault::Underrun;
    e.step(3).unwrap();
    assert_eq!((e.stats.underruns, e.backend.played), (1, 0));
    assert_eq!(e.backend.displayed, 1);
}

#[test]
fn disconnect() {
    let mut e = stream();
    e.backend.fault = Fault::Disconnect;
    e.step(3).unwrap();
    assert_eq!(e.machine().state(), Reconnecting);
    assert_eq!(e.backend.displayed, 0);
}

#[test]
fn preemption() {
    let mut e = stream();
    e.backend.fault = Fault::HiCar;
    e.step(3).unwrap();
    assert_eq!(e.machine().state(), HiCarBusyBackoff);
    assert_eq!(e.backend.played, 0);
}

#[test]
fn stall() {
    let mut e = stream();
    e.backend.fault = Fault::Stall;
    e.step(6001).unwrap();
    e.step(6002).unwrap();
    assert_eq!(e.stats.timeouts, 1);
    assert_eq!(e.machine().state(), Reconnecting);
}

#[test]
fn bounded_touch() {
    let mut e = stream();
    e.backend.pending = 100;
    e.step(3).unwrap();
    assert_eq!(e.stats.touches, TOUCH_LIMIT as u64);
    assert_eq!(e.backend.last_touch, Some(Touch { x: 480, y: 560 }));
}

#[test]
fn frame_rate_bound() {
    let mut e = stream();
    for ms in 3..36 { e.step(ms).unwrap(); }
    assert_eq!(e.backend.displayed, 1);
}

#[test]
fn thirty_frames_per_second() {
    let mut e = stream();
    for ms in 3..1003 { e.step(ms).unwrap(); }
    assert_eq!(e.backend.displayed, 30);
}

#[test]
fn stopped_engine() {
    let mut e = stream();
    e.shutdown().unwrap();
    e.shutdown().unwrap();
    assert!(e.step(4).is_err());
}

#[test]
fn normal_session() {
    let e = simulate(false).unwrap();
    assert_eq!(e.stats.sessions, 1);
    assert_eq!(e.stats.frames, 118);
    assert_eq!(e.stats.touches, 12);
    assert_eq!(e.machine().state(), Shutdown);
}

#[test]
fn injected_session() {
    let e = simulate(true).unwrap();
    let s = &e.stats;
    assert_eq!((s.corrupt, s.underruns, s.disconnects, s.timeouts, s.busy), (1, 1, 1, 1, 1));
    assert_eq!(s.sessions, 4);
    assert!(s.touches > 0);
    assert_eq!(e.machine().history().back().unwrap().from, Streaming);
}
