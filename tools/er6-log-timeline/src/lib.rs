#![forbid(unsafe_code)]
mod parser;
mod redact;
mod report;
use parser::{Clock, Stamp};
use std::{io::{self, BufRead, BufReader}, fs::File, path::Path};

pub const LOGS: [&str; 4] = ["hellocar.log", "consumer.log", "session.log", "wired-ctl.log"];
const MAX_LINE: usize = 65536;
const LIMIT: usize = 32768;

struct Event {
    source: usize,
    line: u64,
    clock: Clock,
    ms: i64,
    tags: redact::Tags,
    duration: Option<i64>,
}
impl Event {
    fn has(&self, key: &str) -> bool { self.tags.contains(&key) }
    fn any(&self, keys: &[&str]) -> bool { keys.iter().any(|key| self.has(key)) }
}

#[derive(Default)]
pub struct Capture {
    files: usize,
    skipped: u64,
    truncated: bool,
    events: Vec<Event>,
    anchor: Option<i64>,
    wall: Option<(i64, i64)>,
}

impl Capture {
    pub fn directory(&mut self, dir: &Path) -> io::Result<()> {
        dir.read_dir()?;
        for name in LOGS { self.file(&dir.join(name))? }
        Ok(())
    }
    pub fn file(&mut self, path: &Path) -> io::Result<()> {
        let file = match File::open(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            other => other?
        };
        if !file.metadata()?.is_file() { return Err(io::ErrorKind::InvalidInput.into()) }
        let source = LOGS.iter().position(|&name| path.file_name() == Some(name.as_ref())).unwrap_or(4 + self.files);
        self.read(source, BufReader::new(file))
    }

    fn read(&mut self, source: usize, mut input: impl BufRead) -> io::Result<()> {
        self.files += 1;
        let mut filter = redact::Filter::default();
        let mut line = 0;
        let mut buf = Vec::new();
        loop {
            buf.clear();
            // Drain through the newline even when the record exceeds the cap.
            let mut oversized = false;
            loop {
                let chunk = input.fill_buf()?;
                if chunk.is_empty() && buf.is_empty() && !oversized { return Ok(()) }
                let n = chunk.iter().position(|&b| b == b'\n').unwrap_or(chunk.len());
                let done = n < chunk.len() || chunk.is_empty();
                oversized |= buf.len() + n > MAX_LINE;
                if !oversized { buf.extend_from_slice(&chunk[..n]) }
                let used = n + usize::from(n < chunk.len());
                input.consume(used);
                if done { break }
            }
            line += 1;
            if oversized { self.skipped += 1; continue }
            let text = String::from_utf8_lossy(&buf);
            let stamp = parser::parse(&text);
            if let Some(Stamp { year: Some(year), ms, relative, .. }) = stamp {
                self.wall.get_or_insert((year, ms));
                if let Some(r) = relative { self.anchor.get_or_insert(ms - r); }
            }
            let tags = filter.extract(&text);
            if tags.is_empty() { continue }
            if self.events.len() >= LIMIT { self.truncated = true; return Ok(()) }
            let (clock, ms) = stamp.map_or((Clock::Unknown, 0), |s| (s.clock, s.ms));
            self.events.push(Event { source, line, clock, ms, tags, duration: None });
        }
    }

    pub fn finish(mut self) -> Report {
        for e in &mut self.events {
            if let (Clock::Relative, Some(offset)) = (e.clock, self.anchor) {
                e.clock = Clock::Wall; e.ms += offset;
            }
            if let (Clock::Syslog, Some((year, reference))) = (e.clock, self.wall) {
                if let Some(ms) = (year - 1..=year + 1).filter_map(|y| parser::with_year(e.ms, y)).min_by_key(|ms| ms.abs_diff(reference)) {
                    e.ms = ms; e.clock = Clock::Wall;
                }
            }
        }
        self.events.sort_by_key(|e| (e.clock, e.ms, e.source, e.line));
        correlate(&mut self.events);
        Report(self)
    }
}

pub struct Report(Capture);

fn correlate(events: &mut [Event]) {
    let mut clock = Clock::Unknown;
    let mut start = None;
    let mut wired = false;
    let mut down = None;
    for e in events {
        if e.clock != clock || e.clock == Clock::Unknown {
            clock = e.clock;
            start = None;
            wired = false;
            down = None;
        }
        if e.has("wwan0") && e.any(&["carrier=1", "operstate=up", "reconnect"]) {
            if !wired { e.tags.push("wwan0_up") }
            wired = true;
        }
        if e.has("transport_selected: usb_ncm") { wired = true; e.tags.push("switch_usb_ncm") }
        if !e.has("usb0") && e.any(&["link_down", "disconnect", "timeout"]) {
            start = None;
            if wired || e.has("wwan0") {
                e.tags.push("wwan0_interruption");
                wired = false;
                down.get_or_insert(e.ms);
            }
        }
        if !e.has("usb0") && e.any(&["wwan0_up", "reconnect", "switch_usb_ncm"]) {
            if let Some(t) = down.take() {
                wired = true;
                e.tags.push("wwan0_recovered");
                if clock != Clock::Unknown { e.duration = Some(e.ms - t) }
            }
        }
        if e.has("auth_failed") || (!e.has("usb0") && e.any(&["timeout", "disconnect", "link_down"])) {
            start = None;
            continue;
        }
        if e.any(&["wired_tcp_accept", "handshake_start"]) {
            start = Some(e.ms);
        } else if e.any(&["transport_selected: usb_ncm", "biz=19", "ccmp"]) {
            start.get_or_insert(e.ms);
        }
        if e.any(&["auth_success", "usb_connection: true", "handshake_complete"]) {
            if let Some(t) = start.take() {
                e.tags.push("handshake_completed");
                if clock != Clock::Unknown { e.duration = Some(e.ms - t) }
            }
        }
    }
}

pub fn selftest() -> bool {
    let mut c = Capture::default();
    if c.read(0, &b"ms=10 wired_tcp_accept\n"[..]).is_err() ||
       c.read(1, &b"ms=45 auth success pin=8765\nms=51 video_error"[..]).is_err() { return false }
    let r = c.finish();
    r.0.events.len() == 3 && r.0.events[1].duration == Some(35) && !r.json().contains("8765") && r.markdown().contains("video_error")
}

#[cfg(test)]
mod tests;
