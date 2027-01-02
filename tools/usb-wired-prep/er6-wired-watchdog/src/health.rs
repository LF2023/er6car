use crate::probe::Sample;
use std::collections::VecDeque;

const WINDOW_MS: u64 = 30_000;
const COOLDOWN_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    WirelessOnly,
    WiredHealthy,
    WiredDegraded,
    WiredStalledFallback,
    Cooldown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    LogWarning,
    FlushWwan0Addr,
    TriggerWirelessFallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub state: State,
    pub action: Action,
}

#[derive(Default)]
pub struct Monitor {
    last: Option<Sample>,
    stalls: u8,
    drops: VecDeque<u64>,
    until: u64,
    latched: bool,
    pub allow_flush: bool,
}

impl Monitor {
    // now is monotonic milliseconds. A flap is one observed falling edge.
    pub fn tick(&mut self, now: u64, sample: Option<Sample>, media_live: Option<bool>) -> Plan {
        use State::*;
        let plan = |state, action| Plan { state, action };
        let previous = self.last;
        self.last = sample;
        if now < self.until {
            return plan(Cooldown, Action::None);
        }
        while matches!(self.drops.front(), Some(&t) if now.saturating_sub(t) > WINDOW_MS) {
            self.drops.pop_front();
        }
        let Some(s) = sample else {
            self.stalls = 0;
            self.drops.clear();
            return plan(WirelessOnly, Action::LogWarning);
        };
        let linked = s.up && s.carrier;
        let was_linked = previous.filter(|p| p.up && p.carrier);
        let stagnant = linked && media_live == Some(false)
            && matches!(was_linked, Some(p) if p.rx == s.rx && p.tx <= s.tx && p.errors <= s.errors);
        if matches!(previous, Some(p) if p.carrier && !s.carrier) {
            self.drops.push_back(now);
        }
        if linked && (media_live == Some(true) || matches!(was_linked, Some(p) if p.rx < s.rx)) {
            self.latched = false;
        }
        self.stalls = if stagnant { self.stalls.saturating_add(1) } else { 0 };
        let storm = self.drops.len() >= 3;
        if storm || (self.stalls >= 3 && !self.latched) {
            self.drops.clear();
            self.stalls = 0;
            self.latched = true;
            self.until = now.saturating_add(COOLDOWN_MS);
            let action = if !storm && self.allow_flush {
                Action::FlushWwan0Addr
            } else {
                Action::TriggerWirelessFallback
            };
            return plan(WiredStalledFallback, action);
        }
        if !linked {
            return plan(WirelessOnly, Action::None);
        }
        if stagnant || matches!(was_linked, Some(p) if s.errors > p.errors) {
            return plan(WiredDegraded, Action::LogWarning);
        }
        plan(WiredHealthy, Action::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use State::*;

    fn up(rx: u64) -> Sample {
        Sample { up: true, carrier: true, rx, ..Sample::default() }
    }
    fn step(m: &mut Monitor, t: u64, rx: u64) -> Plan {
        m.tick(t, Some(up(rx)), Some(false))
    }
    fn stall(m: &mut Monitor) -> Plan {
        for t in 0..3 { step(m, t, 5); }
        step(m, 3, 5)
    }
    fn flap(m: &mut Monitor, t: u64) -> Plan {
        step(m, t - 1, 1);
        m.tick(t, Some(Sample::default()), None)
    }

    #[test]
    fn no_device() {
        assert_eq!(Monitor::default().tick(0, None, None).state, WirelessOnly);
    }
    #[test]
    fn flowing() {
        let mut m = Monitor::default();
        for t in 0..10 { assert_eq!(step(&mut m, t, t).state, WiredHealthy); }
    }
    #[test]
    fn baseline_is_not_stall() {
        assert_eq!(step(&mut Monitor::default(), 0, 0).action, Action::None);
    }
    #[test]
    fn three_intervals() {
        let mut m = Monitor::default();
        step(&mut m, 0, 5);
        assert_eq!(step(&mut m, 1, 5).state, WiredDegraded);
        assert_eq!(step(&mut m, 2, 5).action, Action::LogWarning);
        assert_eq!(step(&mut m, 3, 5), Plan {
            state: WiredStalledFallback, action: Action::TriggerWirelessFallback,
        });
    }
    #[test]
    fn opt_in_flush() {
        let mut m = Monitor { allow_flush: true, ..Monitor::default() };
        assert_eq!(stall(&mut m).action, Action::FlushWwan0Addr);
    }
    #[test]
    fn live_media_prevents_stall() {
        let mut m = Monitor::default();
        for t in 0..6 { assert_eq!(m.tick(t, Some(up(1)), Some(true)).state, WiredHealthy); }
    }
    #[test]
    fn unknown_media_prevents_stall() {
        let mut m = Monitor::default();
        for t in 0..6 { assert_eq!(m.tick(t, Some(up(1)), None).action, Action::None); }
    }
    #[test]
    fn rx_reset() {
        let mut m = Monitor::default();
        for t in 0..3 { step(&mut m, t, 8); }
        assert_eq!(step(&mut m, 3, 0).state, WiredHealthy);
    }
    #[test]
    fn missing_breaks_streak() {
        let mut m = Monitor::default();
        for t in 0..3 { step(&mut m, t, 8); }
        m.tick(3, None, None);
        assert_eq!(step(&mut m, 4, 8).state, WiredHealthy);
    }
    #[test]
    fn errors_warn() {
        let mut m = Monitor::default();
        step(&mut m, 0, 1);
        assert_eq!(m.tick(1, Some(Sample { errors: 1, ..up(2) }), None).state, WiredDegraded);
    }
    #[test]
    fn steady_down_is_one_drop() {
        let mut m = Monitor::default();
        flap(&mut m, 1);
        for t in 2..8 { assert_eq!(m.tick(t, Some(Sample::default()), None).state, WirelessOnly); }
    }
    #[test]
    fn storm_at_boundary_never_flushes() {
        let mut m = Monitor { allow_flush: true, ..Monitor::default() };
        flap(&mut m, 1);
        flap(&mut m, 20);
        assert_eq!(flap(&mut m, 30001).action, Action::TriggerWirelessFallback);
        assert_eq!(flap(&mut m, 30003).state, Cooldown);
    }
    #[test]
    fn old_drop_expires() {
        let mut m = Monitor::default();
        flap(&mut m, 1);
        flap(&mut m, 20);
        assert_eq!(flap(&mut m, 30002).state, WirelessOnly);
    }
    #[test]
    fn cooldown_expires() {
        let mut m = Monitor::default();
        stall(&mut m);
        assert_eq!(step(&mut m, 60002, 6).state, Cooldown);
        assert_eq!(step(&mut m, 60003, 7).state, WiredHealthy);
    }
    #[test]
    fn no_repeat_until_recovered() {
        let mut m = Monitor::default();
        stall(&mut m);
        for t in 60003..60010 { assert_eq!(step(&mut m, t, 5).state, WiredDegraded); }
        for t in 60010..60013 { step(&mut m, t, 6); }
        assert_eq!(step(&mut m, 60013, 6).state, WiredStalledFallback);
    }
}
