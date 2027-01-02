//! ARM32 Linux Type-B input. No device grabs, I/O or native ABI casts.
use crate::compositor::{Rect, HEIGHT, WIDTH};
use crate::Error;

pub const EV_SYN: u16 = 0;
pub const EV_ABS: u16 = 3;
pub const SYN_REPORT: u16 = 0;
pub const SYN_DROPPED: u16 = 3;
pub const ABS_MT_SLOT: u16 = 0x2f;
pub const ABS_MT_POSITION_X: u16 = 0x35;
pub const ABS_MT_POSITION_Y: u16 = 0x36;
pub const ABS_MT_TRACKING_ID: u16 = 0x39;
pub const MAX_SLOTS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent {
    pub tv_sec: u32,
    pub tv_usec: u32,
    pub ev_type: u16,
    pub code: u16,
    pub value: i32,
}

impl InputEvent {
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != 16 {
            return Err(Error::Length);
        }
        let word = |i: usize| [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
        Ok(Self {
            tv_sec: u32::from_le_bytes(word(0)),
            tv_usec: u32::from_le_bytes(word(4)),
            ev_type: u16::from_le_bytes([bytes[8], bytes[9]]),
            code: u16::from_le_bytes([bytes[10], bytes[11]]),
            value: i32::from_le_bytes(word(12)),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    x: (i32, i32),
    y: (i32, i32),
    target: Rect,
}

impl Calibration {
    /// Raw endpoints for left/right and top/bottom. Reversed axes are allowed.
    pub fn new(x: (i32, i32), y: (i32, i32), target: Rect) -> Result<Self, Error> {
        if x.0 == x.1 || y.0 == y.1 {
            return Err(Error::Calibration);
        }
        Ok(Self { x, y, target })
    }

    pub fn map(self, x: i32, y: i32) -> Option<(u16, u16)> {
        fn axis(raw: i32, ends: (i32, i32), screen: usize, start: usize, len: usize) -> Option<u16> {
            let (a, b) = ends;
            if raw < a.min(b) || raw > a.max(b) {
                return None;
            }
            let span = (i64::from(b) - i64::from(a)).abs();
            let delta = (i64::from(raw) - i64::from(a)).abs();
            let pixel = ((delta * (screen - 1) as i64 + span / 2) / span) as usize;
            if pixel < start || pixel >= start + len {
                return None;
            }
            let d = (len - 1).max(1);
            Some((((pixel - start) * 10000 + d / 2) / d) as u16)
        }
        let (left, top, w, h) = self.target.xywh();
        Some((axis(x, self.x, WIDTH, left, w)?, axis(y, self.y, HEIGHT, top, h)?))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub slot: usize,
    pub id: i32,
    pub phase: Phase,
    pub x: u16,
    pub y: u16,
}

#[derive(Default, Clone, Copy)]
struct Slot {
    id: Option<i32>,
    x: Option<i32>,
    y: Option<i32>,
    sent: Option<Touch>,
    changed: bool,
    blocked: bool,
}

impl Slot {
    fn release(&mut self, emit: &mut impl FnMut(Touch)) {
        if let Some(last) = self.sent.take() {
            emit(Touch { phase: Phase::Up, ..last });
        }
    }

    fn report(&mut self, slot: usize, cal: Calibration, emit: &mut impl FnMut(Touch)) {
        if self.changed {
            self.release(emit);
            self.changed = false;
            self.blocked = false;
        }
        if self.blocked {
            return;
        }
        if let (Some(id), Some(rx), Some(ry)) = (self.id, self.x, self.y) {
            if let Some((x, y)) = cal.map(rx, ry) {
                let phase = match self.sent {
                    None => Phase::Down,
                    Some(t) if (t.x, t.y) == (x, y) => return,
                    Some(_) => Phase::Move,
                };
                let touch = Touch { slot, id, phase, x, y };
                self.sent = Some(touch);
                emit(touch);
            } else {
                self.release(emit);
                self.blocked = true;
            }
        }
    }
}

pub struct Decoder {
    cal: Calibration,
    slots: [Slot; MAX_SLOTS],
    current: usize,
    buf: [u8; 16],
    used: usize,
    pending: bool,
    closed: bool,
}

impl Decoder {
    pub fn new(cal: Calibration) -> Self {
        Self {
            cal,
            slots: [Slot::default(); MAX_SLOTS],
            current: 0,
            buf: [0; 16],
            used: 0,
            pending: false,
            closed: false,
        }
    }

    /// Only complete reports produce callbacks. Discard this decoder on error.
    pub fn feed(&mut self, mut bytes: &[u8], mut emit: impl FnMut(Touch)) -> Result<(), Error> {
        if self.closed {
            return Err(Error::Closed);
        }
        while !bytes.is_empty() {
            let take = bytes.len().min(16 - self.used);
            self.buf[self.used..self.used + take].copy_from_slice(&bytes[..take]);
            self.used += take;
            bytes = &bytes[take..];
            if self.used == 16 {
                self.used = 0;
                let event = InputEvent::decode(&self.buf)?;
                if let Err(err) = self.accept(event, &mut emit) {
                    self.closed = true;
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    fn accept(&mut self, e: InputEvent, emit: &mut impl FnMut(Touch)) -> Result<(), Error> {
        match (e.ev_type, e.code) {
            (EV_SYN, SYN_DROPPED) => return Err(Error::SyncLost),
            (EV_SYN, SYN_REPORT) => {
                for (i, slot) in self.slots.iter_mut().enumerate() {
                    slot.report(i, self.cal, emit);
                }
                self.pending = false;
            }
            _ => {
                self.pending = true;
                let s = &mut self.slots[self.current];
                match (e.ev_type, e.code) {
                    (EV_ABS, ABS_MT_SLOT) => {
                        if !(0..MAX_SLOTS as i32).contains(&e.value) {
                            return Err(Error::InvalidSlot);
                        }
                        self.current = e.value as usize;
                    }
                    (EV_ABS, ABS_MT_TRACKING_ID) => {
                        if e.value < -1 {
                            return Err(Error::InvalidTrackingId);
                        }
                        let next = (e.value >= 0).then_some(e.value);
                        s.changed |= s.id != next;
                        s.id = next;
                        // Type B retains axis values when the driver omits unchanged fields.
                    }
                    (EV_ABS, ABS_MT_POSITION_X) => s.x = Some(e.value),
                    (EV_ABS, ABS_MT_POSITION_Y) => s.y = Some(e.value),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// EOF must coincide with a report boundary. Never flush a partial report.
    pub fn finish(self) -> Result<(), Error> {
        if self.closed {
            return Err(Error::Closed);
        }
        if self.used != 0 || self.pending {
            return Err(Error::Truncated);
        }
        Ok(())
    }
}
