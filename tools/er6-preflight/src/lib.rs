#![forbid(unsafe_code)]

mod checks;
mod selftest;
pub mod sha256;
mod source;
#[cfg(test)]
mod tests;

pub use selftest::selftest;
pub use source::Root;
use source::Source;
use std::fmt::Write;
use std::io;
use Status::*;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Status { Pass, Warn, Fail }

impl Status {
    fn name(self) -> &'static str {
        match self { Pass => "PASS", Warn => "WARN", Fail => "FAIL" }
    }
}

// Drop the entire field on a match, including quoted or multiline values.
pub fn redact(s: &str) -> &str {
    let lower = s.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let key = ["serial_number", "serial-number", "serialnumber", "serial number",
        "password", "passwd", "pwd", "psk", "private key", "密码", "vin=", "vin:"]
        .iter().any(|k| lower.contains(k));
    let mac = bytes.windows(17).any(|w| {
        matches!(w[2], b':' | b'-' | b'_') &&
        w.iter().enumerate().all(|(i,b)| if i % 3 == 2 { *b == w[2] } else { b.is_ascii_hexdigit() })
    });
    let compact = bytes.split(|b| !b.is_ascii_hexdigit()).any(|w| w.len() == 12);
    let dotted = bytes.windows(14).any(|w| w[4] == b'.' && w[9] == b'.' &&
        w.iter().enumerate().all(|(i,b)| i == 4 || i == 9 || b.is_ascii_hexdigit()));
    let vin = bytes.split(|b| !b.is_ascii_alphanumeric()).any(|w|
        w.len() == 17 && w.iter().all(|b| !matches!(b, b'i' | b'o' | b'q')));
    if key || mac || compact || dotted || vin { "[REDACTED]" } else { s }
}

fn quote(value: &str) -> String {
    let mut out = String::from("\"");
    for c in redact(value).chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub struct Check {
    pub id: &'static str,
    pub status: Status,
    pub summary: &'static str,
    pub details: Vec<String>,
}

fn check(id: &'static str, status: Status, summary: &'static str, details: Vec<String>) -> Check {
    Check { id: redact(id), status, summary: redact(summary),
        details: details.iter().map(|s| redact(s).to_owned()).collect() }
}

pub struct Report(pub Vec<Check>);

impl Report {
    pub fn overall(&self) -> Status {
        self.0.iter().map(|c| c.status).max().unwrap_or(Fail)
    }

    pub fn exit_code(&self) -> u8 { u8::from(self.overall() == Fail) }

    pub fn json(&self) -> String {
        let count = |s| self.0.iter().filter(|c| c.status == s).count();
        let items = self.0.iter().map(|c| {
            let details = c.details.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",");
            format!(r#"{{"id":{},"status":{},"summary":{},"details":[{}]}}"#,
                quote(c.id), quote(c.status.name()), quote(c.summary), details)
        }).collect::<Vec<_>>().join(",");
        format!(r#"{{"overall":"{}","counts":{{"PASS":{},"WARN":{},"FAIL":{}}},"checks":[{}]}}"#,
            self.overall().name(), count(Pass), count(Warn), count(Fail), items)
    }
}

pub struct Options {
    pub min: u64,
    pub warn: u64,
    pub df: Option<String>,
    pub alsa: Option<String>,
    pub state: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self { min: 256, warn: 512, df: None, alsa: None, state: None }
    }
}

pub fn inspect(root: &Root, options: &Options) -> io::Result<Report> {
    run(root, options)
}

fn run(root: &dyn Source, o: &Options) -> io::Result<Report> {
    let snapshot = |p: &Option<String>| p.as_deref().map(|s| root.read(s)).transpose();
    let (df, state, alsa) = (snapshot(&o.df)?, snapshot(&o.state)?, snapshot(&o.alsa)?);
    Ok(Report(vec![
        checks::mount(root), checks::backup(root), checks::space(root, o, df),
        checks::locks(root), checks::network(root), checks::daily(root, state),
        checks::audio(root, alsa),
    ]))
}
