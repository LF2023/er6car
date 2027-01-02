use crate::hwnearby::{IP, MASK};
use crate::sysfs::{safe_iface, Phone};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    SendHwNearby { bus: u16, dev: u16 },
    ConfigureNet { iface: String, ip: &'static str, netmask: &'static str },
    WaitExpired,
}

#[derive(Default)]
struct State {
    path: String,
    vid: u16,
    sent: bool,
    deadline: Option<Duration>,
    configured: Option<String>,
    attempts: u8,
    retry_at: Duration,
}

pub struct HotplugSupervisor {
    states: BTreeMap<(u16, u16), State>,
    wait: Duration,
}

impl HotplugSupervisor {
    pub fn new(ncm_wait_secs: u64) -> Self {
        Self { states: BTreeMap::new(), wait: Duration::from_secs(ncm_wait_secs) }
    }

    // Called only with a complete snapshot. Poll errors must not simulate unplug.
    pub fn poll(&mut self, phones: &[Phone], now: Duration) -> Vec<(Phone, Action)> {
        self.states.retain(|&(bus, dev), s| phones.iter().any(|p|
            p.eligible() && p.bus == bus && p.dev == dev && s.path == p.path && s.vid == p.vid));
        let mut out = Vec::new();
        for p in phones.iter().filter(|p| p.eligible()) {
            let s = self.states.entry((p.bus, p.dev)).or_insert_with(|| State {
                path: p.path.clone(), vid: p.vid, ..State::default()
            });
            if p.ncm {
                if s.deadline.take().is_some() || !s.sent {
                    s.attempts = 0;
                    s.retry_at = Duration::ZERO;
                }
                s.sent = true;
                if let Some(iface) = p.iface.as_deref().filter(|i| safe_iface(i)) {
                    if s.configured.as_deref() != Some(iface) && s.attempts < 3 && now >= s.retry_at {
                        s.configured = Some(iface.into());
                        out.push((p.clone(), Action::ConfigureNet {
                            iface: iface.into(), ip: IP, netmask: MASK,
                        }));
                    }
                } else {
                    s.configured = None;
                }
            } else if s.sent {
                s.configured = None;
                if matches!(s.deadline, Some(t) if now >= t) {
                    s.deadline = None;
                    s.attempts = 0;
                    s.retry_at = Duration::ZERO;
                    out.push((p.clone(), Action::WaitExpired));
                }
            } else if p.iface.is_none() && s.attempts < 3 && now >= s.retry_at {
                s.sent = true;
                s.deadline = Some(now + self.wait);
                out.push((p.clone(), Action::SendHwNearby { bus: p.bus, dev: p.dev }));
            }
        }
        out
    }

    // Only safe before ioctl entry, or after an unsuccessful ifconfig.
    pub fn retry(&mut self, p: &Phone, action: &Action, now: Duration) {
        if let Some(s) = self.states.get_mut(&(p.bus, p.dev)) {
            match action {
                Action::SendHwNearby { .. } => {
                    s.sent = false;
                    s.deadline = None;
                }
                Action::ConfigureNet { .. } => s.configured = None,
                Action::WaitExpired => return,
            }
            s.attempts += 1;
            s.retry_at = now + Duration::from_secs(5 * u64::from(s.attempts));
        }
    }
}

pub fn parse_port(s: &str) -> Option<u16> {
    if s.starts_with('0') || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

// Match complete, unescaped JSON tokens on the same log line. Never combine
// events across lines, accept a numeric prefix, or unescape arbitrary log data.
pub fn parse_base_port_from_log(log: &str) -> Option<u16> {
    log.lines().rev().find_map(|line| {
        let line = line.trim();
        if !line.ends_with('}') || !line.contains("\"listeners_bound\"") {
            return None;
        }
        let mut rest = line;
        let mut bound = false;
        let mut port = None;
        while let Some((before, after)) = rest.split_once('"') {
            let mut escaped = false;
            let end = after.bytes().position(|b| {
                let close = b == b'"' && !escaped;
                escaped = b == b'\\' && !escaped;
                close
            })?;
            let token = &after[..end];
            rest = after[end + 1..].trim_start();
            if token == "listeners_bound" && before.trim_end().ends_with(':')
                && rest.starts_with([',', '}']) {
                bound = true;
            }
            if token == "base_port" && rest.starts_with(':') {
                if port.is_some() {
                    return None;
                }
                let value = rest[1..].trim_start().split_once([',', '}'])?.0.trim_end();
                port = Some(parse_port(value)?);
            }
        }
        if bound { port } else { None }
    })
}

pub fn log_port(path: &Path) -> Option<u16> {
    const LIMIT: u64 = 65536;
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let offset = len.saturating_sub(LIMIT);
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = Vec::new();
    file.take(LIMIT).read_to_end(&mut buf).ok()?;
    let tail = String::from_utf8_lossy(&buf);
    let lines = if offset == 0 { &tail[..] } else { tail.split_once('\n')?.1 };
    parse_base_port_from_log(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone() -> Phone {
        Phone { path: "2-1".into(), bus: 2, dev: 7, vid: 0x12d1, pid: 1,
                ncm: false, iface: None }
    }

    fn poll(s: &mut HotplugSupervisor, p: &Phone, t: u64) -> Vec<Action> {
        s.poll(std::slice::from_ref(p), Duration::from_secs(t))
            .into_iter().map(|(_, a)| a).collect()
    }

    #[test]
    fn lifecycle() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        let send = Action::SendHwNearby { bus: 2, dev: 7 };
        assert_eq!(poll(&mut s, &p, 0), [send.clone()]);
        assert!(poll(&mut s, &p, 4).is_empty());
        p.ncm = true;
        p.iface = Some("wwan0".into());
        assert_eq!(poll(&mut s, &p, 5), [Action::ConfigureNet {
            iface: "wwan0".into(), ip: IP, netmask: MASK,
        }]);
        assert!(poll(&mut s, &p, 6).is_empty());
        assert!(s.poll(&[], Duration::from_secs(7)).is_empty());
        assert_eq!(poll(&mut s, &phone(), 8), [send]);
    }

    #[test]
    fn late_ncm_after_timeout() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        assert_eq!(poll(&mut s, &p, 0).len(), 1);
        assert_eq!(poll(&mut s, &p, 15), [Action::WaitExpired]);
        assert!(poll(&mut s, &p, 60).is_empty());
        p.ncm = true;
        p.iface = Some("ncm1".into());
        assert!(matches!(poll(&mut s, &p, 61)[0], Action::ConfigureNet { .. }));
    }

    #[test]
    fn reenumerated_ncm() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        assert_eq!(poll(&mut s, &p, 0).len(), 1);
        p.dev = 8;
        p.ncm = true;
        p.iface = Some("wwan0".into());
        assert!(matches!(poll(&mut s, &p, 5)[0], Action::ConfigureNet { .. }));
    }

    #[test]
    fn cooldown_bounded() {
        let mut s = HotplugSupervisor::new(15);
        let p = phone();
        for t in [0, 5, 15] {
            let a = poll(&mut s, &p, t).remove(0);
            s.retry(&p, &a, Duration::from_secs(t));
            assert!(poll(&mut s, &p, t + 1).is_empty());
        }
        assert!(poll(&mut s, &p, 1000).is_empty());
        assert!(s.poll(&[], Duration::from_secs(1001)).is_empty());
        assert_eq!(poll(&mut s, &p, 1002).len(), 1);
    }

    #[test]
    fn network_retry_never_retriggers_usb() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        p.ncm = true;
        p.iface = Some("wwan0".into());
        for t in [0, 5, 15] {
            let a = poll(&mut s, &p, t).remove(0);
            assert!(matches!(a, Action::ConfigureNet { .. }));
            s.retry(&p, &a, Duration::from_secs(t));
            assert!(poll(&mut s, &p, t + 1).is_empty());
        }
        assert!(poll(&mut s, &p, 60).is_empty());
        assert!(poll(&mut s, &phone(), 61).is_empty());
    }

    #[test]
    fn bound_without_netdev_suppresses_trigger() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        p.ncm = true;
        assert!(poll(&mut s, &p, 0).is_empty());
        p.iface = Some("wwan0".into());
        assert!(matches!(poll(&mut s, &p, 1)[0], Action::ConfigureNet { .. }));
    }

    #[test]
    fn tbox_and_usb0() {
        let mut s = HotplugSupervisor::new(15);
        let mut p = phone();
        p.vid = 0x05c6;
        p.pid = 0x902d;
        assert!(poll(&mut s, &p, 0).is_empty());
        p.vid = 0x12d1;
        p.bus = 5;
        p.path = "5-1".into();
        assert!(poll(&mut s, &p, 1).is_empty());
        p = phone();
        p.ncm = true;
        p.iface = Some("usb0".into());
        assert!(poll(&mut s, &p, 2).is_empty());
    }

    #[test]
    fn newest_bound_record() {
        let log = r#"{"event":"listeners_bound","base_port":4005}
                     {"base_port" : 65535, "event" : "listeners_bound"}
                     {"event":"other","base_port":3000}"#;
        assert_eq!(parse_base_port_from_log(log), Some(65535));
    }

    #[test]
    fn invalid_ports() {
        for value in ["0", "-1", "65536", "123x", "3.5", "1e2", "\"4005\"", ""] {
            let line = format!(r#"{{"event":"listeners_bound","base_port":{value}}}"#);
            assert_eq!(parse_base_port_from_log(&line), None);
        }
    }

    #[test]
    fn unrelated_or_partial() {
        for line in [r#"{"msg":"listeners_bound failed","base_port":42}"#,
                     r#"{"event":"listeners_bound","base_port":42"#,
                     r#"{"event":"listeners_bound","base_port":42,"base_port":43}"#,
                     "{\"event\":\"listeners_bound\"}\n{\"base_port\":42}"] {
            assert_eq!(parse_base_port_from_log(line), None);
        }
    }
}
