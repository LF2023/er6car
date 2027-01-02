use crate::arbiter::Lease;
use crate::config::Config;
use crate::state::{Machine, State};
use std::io;

const MAGIC: [u8; 4] = *b"ER6F";
pub const TOUCH_LIMIT: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub x: u16,
    pub y: u16,
}

pub struct Frame {
    pub magic: [u8; 4],
    pub payload: Box<[u8]>,
}

pub trait DongleTransport {
    fn busy(&self) -> bool;
    fn probe(&mut self) -> bool;
    fn handshake(&mut self) -> bool;
    fn connected(&self) -> bool;
    fn heartbeat(&mut self) -> bool;
    fn frame(&mut self) -> Option<Frame>;
    fn audio(&mut self) -> Option<[i16; 480]>;
    fn send_touch(&mut self, touch: Touch);
}

pub trait DisplaySink {
    fn present(&mut self, frame: Frame, viewport: (u16, u16));
}

pub trait AudioSink {
    fn play(&mut self, pcm: &[i16; 480]);
}

pub trait InputSource {
    fn touch(&mut self) -> Option<Touch>;
}

#[derive(Default, Debug)]
pub struct Stats {
    pub frames: u64,
    pub corrupt: u64,
    pub underruns: u64,
    pub audio: u64,
    pub touches: u64,
    pub disconnects: u64,
    pub timeouts: u64,
    pub busy: u64,
    pub sessions: u64,
}

pub struct Engine<B> {
    config: Config,
    machine: Machine,
    lease: Option<Lease>,
    locked: bool,
    poll_at: u64,
    frame_at: u128,
    pub backend: B,
    pub stats: Stats,
}

impl<B: DongleTransport + DisplaySink + AudioSink + InputSource> Engine<B> {
    pub fn new(config: Config, backend: B) -> Result<Self, &'static str> {
        config.validate()?;
        Ok(Self {
            machine: Machine::new(config.timeout_ms), config, backend,
            locked: false, lease: None, stats: Stats::default(), poll_at: 0, frame_at: 0,
        })
    }

    // Explicit opt-in for cooperative process arbitration. CLI simulations never use it.
    pub fn with_lock(mut self) -> Self {
        self.locked = true;
        self
    }

    pub fn machine(&self) -> &Machine { &self.machine }

    pub fn shutdown(&mut self) -> io::Result<()> {
        if self.machine.state() != State::Shutdown {
            self.machine.transition(State::Shutdown).map_err(io::Error::other)?;
        }
        self.release()
    }

    fn release(&mut self) -> io::Result<()> {
        if let Some(lease) = &mut self.lease { lease.release()?; }
        self.lease = None;
        Ok(())
    }

    pub fn step(&mut self, ms: u64) -> io::Result<()> {
        use State::*;
        let prior = self.machine.state();
        if prior == Shutdown { return Err(io::Error::other("stopped")); }
        self.machine.tick(ms).map_err(io::Error::other)?;
        if prior == Streaming && self.machine.state() == Reconnecting {
            self.stats.timeouts += 1;
        }
        let mut busy = self.backend.busy();
        if let Some(lease) = &self.lease {
            busy |= !lease.owns().unwrap_or(false);
        }
        if busy || self.machine.state() == Reconnecting {
            self.release()?;
        }
        if !busy && self.locked && self.lease.is_none() && ms >= self.machine.retry_at() {
            self.lease = Lease::acquire(&self.config.lock_path)?;
            busy = self.lease.is_none();
        }
        if busy && self.machine.state() != HiCarBusyBackoff { self.stats.busy += 1; }
        self.machine.admission(busy).map_err(io::Error::other)?;
        if self.machine.state() != prior { return Ok(()); }
        let next = match prior {
            Probing if self.backend.probe() => Handshaking,
            Handshaking if self.backend.handshake() => {
                self.stats.sessions += 1;
                self.poll_at = ms;
                self.frame_at = 0;
                Streaming
            }
            Streaming if self.backend.connected() => {
                self.route(ms);
                return Ok(());
            }
            Streaming | Handshaking | Probing => {
                self.stats.disconnects += 1;
                Reconnecting
            }
            _ => return Ok(()),
        };
        self.machine.transition(next).map_err(io::Error::other)?;
        if next == Reconnecting { self.release()?; }
        Ok(())
    }

    fn route(&mut self, ms: u64) {
        let c = &self.config;
        if ms >= self.poll_at {
            if self.backend.heartbeat() { self.machine.heartbeat(); }
            self.poll_at = ms.saturating_add(c.interval_ms);
        }
        let end = c.height - c.bottom;
        // Scaled deadlines preserve fractional milliseconds without catch-up bursts.
        let scaled = u128::from(ms) * u128::from(c.fps);
        if self.frame_at == 0 { self.frame_at = scaled; }
        if scaled >= self.frame_at {
            if scaled - self.frame_at >= 1000 { self.frame_at = scaled; }
            self.frame_at += 1000;
            if let Some(frame) = self.backend.frame() {
                if frame.magic == MAGIC && (1..=4_194_304).contains(&frame.payload.len()) {
                    self.backend.present(frame, (c.top, end));
                    self.stats.frames += 1;
                } else {
                    self.stats.corrupt += 1;
                }
            }
        }
        match self.backend.audio() {
            Some(pcm) => {
                self.backend.play(&pcm);
                self.stats.audio += 1;
            }
            None => self.stats.underruns += 1,
        }
        for _ in 0..TOUCH_LIMIT {
            let Some(mut t) = self.backend.touch() else { break };
            if t.x < c.width && (c.top..end).contains(&t.y) {
                t.y -= c.top;
                self.backend.send_touch(t);
                self.stats.touches += 1;
            }
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    #[default]
    None, Disconnect, BadMagic, Stall, HiCar, Underrun,
}

#[derive(Default)]
pub struct MockBackend {
    pub fault: Fault,
    pub pending: u16,
    pub last_touch: Option<Touch>,
    pub displayed: u64,
    pub played: u64,
}

impl DongleTransport for MockBackend {
    fn busy(&self) -> bool { self.fault == Fault::HiCar }
    fn probe(&mut self) -> bool { self.connected() }
    fn handshake(&mut self) -> bool { self.connected() }
    fn connected(&self) -> bool { self.fault != Fault::Disconnect }
    fn heartbeat(&mut self) -> bool { self.fault != Fault::Stall }
    fn frame(&mut self) -> Option<Frame> {
        Some(Frame {
            magic: if self.fault == Fault::BadMagic { [0; 4] } else { MAGIC },
            payload: vec![1, 2, 3].into_boxed_slice(),
        })
    }
    fn audio(&mut self) -> Option<[i16; 480]> {
        (self.fault != Fault::Underrun).then_some([1; 480])
    }
    fn send_touch(&mut self, touch: Touch) { self.last_touch = Some(touch); }
}

impl DisplaySink for MockBackend {
    fn present(&mut self, _: Frame, _: (u16, u16)) { self.displayed += 1; }
}

impl AudioSink for MockBackend {
    fn play(&mut self, _: &[i16; 480]) { self.played += 1; }
}

impl InputSource for MockBackend {
    fn touch(&mut self) -> Option<Touch> {
        self.pending = self.pending.checked_sub(1)?;
        Some(Touch { x: 480, y: 640 })
    }
}

pub fn simulate(faults: bool) -> io::Result<Engine<MockBackend>> {
    let mut engine = Engine::new(Config::default(), MockBackend::default())
        .map_err(io::Error::other)?;
    for i in 0..=120 {
        engine.backend.fault = match (faults, i) {
            (true, 4) => Fault::BadMagic,
            (true, 5) => Fault::Underrun,
            (true, 6) => Fault::Disconnect,
            (true, 16..=80) => Fault::Stall,
            (true, 90..=95) => Fault::HiCar,
            _ => Fault::None,
        };
        if i % 10 == 3 { engine.backend.pending += 1; }
        engine.step(i * 100)?;
    }
    engine.shutdown()?;
    Ok(engine)
}
