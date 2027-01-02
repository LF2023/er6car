#![forbid(unsafe_code)]

mod json;
pub use json::quote;

use std::collections::BTreeMap;

pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;

#[derive(Debug, PartialEq, Eq)]
pub struct InputEvent {
    pub tv_sec: u32,
    pub tv_usec: u32,
    pub ev_type: u16,
    pub code: u16,
    pub value: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Length,
    Microseconds,
}

pub fn decode(bytes: &[u8]) -> Result<InputEvent, DecodeError> {
    if bytes.len() != 16 {
        return Err(DecodeError::Length);
    }
    let event = InputEvent {
        tv_sec: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
        tv_usec: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
        ev_type: u16::from_le_bytes(bytes[8..10].try_into().unwrap()),
        code: u16::from_le_bytes(bytes[10..12].try_into().unwrap()),
        value: i32::from_le_bytes(bytes[12..16].try_into().unwrap()),
    };
    if event.tv_usec >= 1_000_000 {
        return Err(DecodeError::Microseconds);
    }
    Ok(event)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Next, Previous, PlayPause, Pickup, Hangup, Voice, Src, Unknown(u16),
}

pub fn default_key(code: u16) -> Key {
    match code {
        163 => Key::Next,
        165 => Key::Previous,
        164 => Key::PlayPause,
        444 | 169 => Key::Pickup,
        445 => Key::Hangup,
        582 | 217 => Key::Voice,
        373 | 148 => Key::Src,
        _ => Key::Unknown(code),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Native, HiCar, CarPlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Native, HiCar, CarPlay, Drop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    ShortPress, LongPress, DebouncedDrop,
}

pub struct Config {
    pub mode: Mode,
    pub call_active: bool,
    pub call_mode: Option<Mode>,
    pub debounce_ms: u32,
    pub long_ms: u32,
    pub overrides: BTreeMap<u16, Key>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Native,
            call_active: false,
            call_mode: None,
            debounce_ms: 40,
            long_ms: 600,
            overrides: BTreeMap::new(),
        }
    }
}

impl Config {
    pub fn route(&self, key: Key, gesture: Gesture) -> Target {
        if gesture == Gesture::DebouncedDrop {
            return Target::Drop;
        }
        let mode = match key {
            Key::Pickup | Key::Hangup if self.call_active => self.call_mode.unwrap_or(self.mode),
            Key::Src | Key::Unknown(_) => Mode::Native,
            _ => self.mode,
        };
        match mode {
            Mode::Native => Target::Native,
            Mode::HiCar => Target::HiCar,
            Mode::CarPlay => Target::CarPlay,
        }
    }
}

#[derive(Default, Debug)]
pub struct Stats {
    pub records: u64,
    pub syn: u64,
    pub key: u64,
    pub other: u64,
    pub truncated_bytes: usize,
    pub invalid_usec: u64,
    pub backwards: u64,
    pub time_overflow: u64,
    pub wraps: u64,
    pub invalid_value: u64,
    pub repeats: u64,
    pub bounce_press: u64,
    pub bounce_release: u64,
    pub unmatched_release: u64,
    pub dangling_press: u64,
}

impl Stats {
    pub fn anomalies(&self) -> u64 {
        u64::from(self.truncated_bytes != 0) + self.invalid_usec + self.backwards + self.time_overflow
            + self.invalid_value + self.unmatched_release + self.dangling_press
    }

    pub fn dropped(&self) -> u64 {
        self.anomalies() + self.repeats + self.bounce_press + self.bounce_release
    }
}

#[derive(Debug)]
pub struct Action {
    pub code: u16,
    pub key: Key,
    pub gesture: Gesture,
    pub timestamp_ms: u64,
    pub duration_ms: u64,
    pub target: Target,
    pub switch_hint: bool,
    order: u64,
}

#[derive(Default, Debug)]
pub struct Report {
    pub stats: Stats,
    pub events: Vec<Action>,
}

#[derive(Default)]
struct Button {
    down: Option<u64>,
    // Keep a tentative release until the next edge on this code or EOF.
    up: Option<(u64, u64)>,
}

impl Report {
    fn emit(&mut self, cfg: &Config, code: u16, stamp: (u64, u64), start: u64, drop: bool) {
        let (at, order) = stamp;
        let key = cfg.overrides.get(&code).copied().unwrap_or_else(|| default_key(code));
        let duration_ms = (at - start) / 1000;
        let gesture = if drop {
            Gesture::DebouncedDrop
        } else if duration_ms >= u64::from(cfg.long_ms) {
            Gesture::LongPress
        } else {
            Gesture::ShortPress
        };
        self.events.push(Action {
            code, key, gesture, order, timestamp_ms: at / 1000, duration_ms,
            target: cfg.route(key, gesture),
            switch_hint: key == Key::Src && gesture == Gesture::LongPress,
        });
    }

    fn edge(&mut self, cfg: &Config, button: &mut Button, code: u16, now: u64, press: bool) {
        let window = u64::from(cfg.debounce_ms) * 1000;
        let stamp = (now, self.stats.records);
        if let Some(release @ (up, _)) = button.up {
            if now - up < window {
                if press {
                    // Cancel both edges of a brief interruption, retaining the original down.
                    self.stats.bounce_release += 1;
                    self.stats.bounce_press += 1;
                    self.emit(cfg, code, release, button.down.unwrap(), true);
                    self.emit(cfg, code, stamp, up, true);
                    button.up = None;
                } else {
                    self.stats.bounce_release += 1;
                    self.emit(cfg, code, stamp, up, true);
                }
                return;
            }
            self.emit(cfg, code, release, button.down.take().unwrap(), false);
            button.up = None;
        }
        match (press, button.down) {
            (true, None) => button.down = Some(now),
            (true, Some(start)) => {
                self.stats.bounce_press += 1;
                self.emit(cfg, code, stamp, start, true);
            }
            (false, Some(_)) => button.up = Some(stamp),
            (false, None) => self.stats.unmatched_release += 1,
        }
    }
}

pub fn replay(bytes: &[u8], cfg: &Config) -> Report {
    let mut report = Report::default();
    let mut buttons = BTreeMap::<u16, Button>::new();
    let mut last = None;
    let mut records = bytes.chunks_exact(16);
    report.stats.truncated_bytes = records.remainder().len();
    for raw in &mut records {
        let stats = &mut report.stats;
        stats.records += 1;
        let Ok(event) = decode(raw) else {
            stats.invalid_usec += 1;
            continue;
        };
        let sec = u64::from(event.tv_sec);
        let mut wraps = stats.wraps;
        // Serial arithmetic: reject ambiguous half-range jumps and stale pre-wrap frames.
        if let Some(prev) = last {
            let prev_sec = (prev / 1_000_000u64) as u32;
            if event.tv_sec.wrapping_sub(prev_sec) >= 1 << 31 {
                stats.backwards += 1;
                continue;
            }
            if event.tv_sec < prev_sec {
                wraps += 1;
            }
        }
        let Some(now) = ((wraps << 32) + sec).checked_mul(1_000_000)
            .and_then(|base| base.checked_add(u64::from(event.tv_usec))) else {
            stats.time_overflow += 1;
            continue;
        };
        if last.is_some_and(|prev| now < prev) {
            stats.backwards += 1;
            continue;
        }
        stats.wraps = wraps;
        last = Some(now);
        match event.ev_type {
            EV_SYN => stats.syn += 1,
            EV_KEY => {
                stats.key += 1;
                match event.value {
                    2 => stats.repeats += 1,
                    0 | 1 => report.edge(cfg, buttons.entry(event.code).or_default(),
                                         event.code, now, event.value == 1),
                    _ => stats.invalid_value += 1,
                }
            }
            _ => stats.other += 1,
        }
    }
    for (code, button) in buttons {
        match (button.down, button.up) {
            (Some(start), Some(up)) => report.emit(cfg, code, up, start, false),
            (Some(_), None) => report.stats.dangling_press += 1,
            _ => {}
        }
    }
    report.events.sort_unstable_by_key(|event| event.order);
    report
}

#[cfg(test)]
mod tests;
