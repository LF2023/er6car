use super::{Clock, Event, Report, LOGS};
use std::{collections::BTreeMap, fmt::Write};

const FAULTS: &[&str] = &["duplicate_rtsp_status", "video_error", "pipeline_blocked_restart", "xrun", "underrun", "auth_failed", "link_down", "disconnect", "timeout", "wwan0_interruption", "usb0_blocked", "usb0_ignored"];

fn number(n: Option<i64>, missing: &str) -> String {
    n.map_or_else(|| missing.to_owned(), |x| x.to_string())
}

impl Event {
    fn timestamp(&self) -> Option<i64> { (self.clock != Clock::Unknown).then_some(self.ms) }
    fn source_name(&self) -> String {
        LOGS.get(self.source).map_or_else(|| format!("file-{}", self.source - 3), |s| s.to_string())
    }
}

impl Report {
    pub(crate) fn durations(&self) -> impl Iterator<Item=i64> + '_ {
        self.0.events.iter().filter(|e| e.has("handshake_completed")).filter_map(|e| e.duration)
    }
    pub(crate) fn faults(&self) -> BTreeMap<&'static str, usize> {
        let mut counts = BTreeMap::new();
        for e in &self.0.events {
            for &key in FAULTS {
                if e.has(key) { *counts.entry(key).or_default() += 1 }
            }
        }
        counts
    }
    // All string fields are closed vocabularies of printable ASCII without
    // quotes or backslashes. Never interpolate paths, raw text or OS errors.
    pub fn json(&self) -> String {
        let c = &self.0;
        let mut out = format!(r#"{{"files_read":{},"total_events":{},"oversized_lines":{},"truncated":{},"handshake_durations_ms":["#, c.files, c.events.len(), c.skipped, c.truncated);
        for (i, n) in self.durations().enumerate() {
            if i > 0 { out.push(',') }
            write!(out, "{n}").unwrap();
        }
        out.push_str(r#"],"anomalies":{"#);
        for (i, (key, n)) in self.faults().iter().enumerate() {
            if i > 0 { out.push(',') }
            write!(out, r#""{key}":{n}"#).unwrap();
        }
        out.push_str(r#"},"timeline":["#);
        for (i, e) in c.events.iter().enumerate() {
            if i > 0 { out.push(',') }
            write!(out, r#"{{"timestamp_ms":{},"clock":"{}","source":"{}","line":{},"markers":["{}"],"duration_ms":{}}}"#,
                number(e.timestamp(), "null"), e.clock.name(), e.source_name(), e.line, e.tags.join(r#"",""#), number(e.duration, "null")).unwrap();
        }
        out.push_str("]}");
        out
    }
    pub fn markdown(&self) -> String {
        let c = &self.0;
        let mut out = format!("# ER6 fault timeline\n\nFiles read: {} | Events: {} | Oversized lines skipped: {} | Truncated: {}\n\n## Root-cause markers and latency\n\n", c.files, c.events.len(), c.skipped, c.truncated);
        let times = self.durations().map(|n| n.to_string()).collect::<Vec<_>>();
        writeln!(out, "Handshake durations (ms): {}\n", if times.is_empty() { "none".to_string() } else { times.join(", ") }).unwrap();
        let counts = self.faults();
        if counts.is_empty() { out.push_str("No anomaly markers detected.\n") }
        for (key, n) in counts { writeln!(out, "- `{key}`: {n}").unwrap() }
        out.push_str("\n## Timeline\n\n| Clock | Time (ms) | Source | Line | Markers | Duration (ms) |\n|---|---:|---|---:|---|---:|\n");
        for e in &c.events {
            writeln!(out, "| {} | {} | {} | {} | {} | {} |", e.clock.name(), number(e.timestamp(), "-"), e.source_name(), e.line, e.tags.join(", "), number(e.duration, "-")).unwrap();
        }
        out
    }
}
