use super::Report;
use std::fmt::Write;

pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0'..='\u{1f}' => write!(out, "\\u{:04x}", ch as u32).unwrap(),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

impl Report {
    pub fn json(&self) -> String {
        let s = &self.stats;
        let mut out = String::from("{\"stats\":{");
        macro_rules! fields {
            ($($name:ident),+) => {
                $(write!(out, "\"{}\":{},", stringify!($name), s.$name).unwrap();)+
            };
        }
        fields!(records, syn, key, other, truncated_bytes, invalid_usec, backwards, time_overflow, wraps,
                invalid_value, repeats, bounce_press, bounce_release, unmatched_release,
                dangling_press);
        write!(out, "\"truncated\":{},\"anomalies\":{},\"dropped\":{}}},\"events\":[",
               u8::from(s.truncated_bytes != 0), s.anomalies(), s.dropped()).unwrap();
        for (i, e) in self.events.iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            write!(out, concat!("{{\"code\":{},\"key\":\"{:?}\",\"gesture\":\"{:?}\",",
                                "\"timestamp_ms\":{},\"duration_ms\":{},",
                                "\"target\":\"{:?}\",\"switch_hint\":{}}}"),
                   e.code, e.key, e.gesture, e.timestamp_ms, e.duration_ms,
                   e.target, e.switch_hint).unwrap();
        }
        out.push_str("]}");
        out
    }
}
