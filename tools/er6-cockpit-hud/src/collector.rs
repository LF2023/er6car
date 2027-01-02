use crate::redact::Event;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

const TAIL: u64 = 128 * 1024;
const LOGS: &[&str] = &["tmp/hellocar.log", "var/log/hellocar.log", "hellocar.log"];
const PEERS: &[&str] = &[
    "var/lib/hellocar/trusted_peers", "etc/hellocar/trusted_peers",
    "tmp/hellocar/trusted_peers", "tmp/trusted_peers", "trusted_peers",
];

#[derive(Debug)]
pub struct Snapshot {
    pub transport_selected: &'static str,
    pub wired_tcp_accept: bool,
    pub media_live: bool,
    pub fps: Option<u32>,
    pub kbps: Option<u32>,
    pub mic_phase: &'static str,
    pub trusted_peers: usize,
    pub operstate: &'static str,
    pub carrier: Option<bool>,
    pub lock_present: bool,
    pub owner: &'static str,
    pub events: Vec<String>,
}

fn first_file(root: &Path, paths: &[&str]) -> Option<File> {
    paths.iter().find_map(|path| {
        let path = root.join(path);
        if path.is_file() { File::open(path).ok() } else { None }
    })
}

fn tail(root: &Path) -> io::Result<Vec<u8>> {
    let mut file = first_file(root, LOGS).ok_or(io::ErrorKind::NotFound)?;
    let start = file.metadata()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start.saturating_sub(1)))?;
    let mut bytes = Vec::new();
    file.take(TAIL + 1).read_to_end(&mut bytes)?;
    if start != 0 {
        let skip = bytes.iter().position(|&b| b == b'\n').map_or(bytes.len(), |i| i + 1);
        bytes.drain(..skip);
    }
    Ok(bytes)
}

// Count nonempty, non-comment records directly in byte buffers. No peer
// string is constructed, parsed, stored in the snapshot, or logged.
fn count_records(mut input: impl BufRead) -> io::Result<usize> {
    let mut count = 0;
    let mut started = false;
    loop {
        let buf = input.fill_buf()?;
        if buf.is_empty() { return Ok(count); }
        for &byte in buf {
            if byte == b'\n' {
                started = false;
            } else if !started && !byte.is_ascii_whitespace() {
                started = true;
                if byte != b'#' { count += 1; }
            }
        }
        let n = buf.len();
        input.consume(n);
    }
}

fn peer_count(root: &Path) -> usize {
    for name in PEERS {
        let path = root.join(name);
        if path.is_dir() {
            return fs::read_dir(path).map(|entries| entries.flatten().count()).unwrap_or(0);
        }
        if path.is_file() {
            return File::open(path).and_then(|f| {
                if f.metadata()?.len() > 1024 * 1024 { return Ok(0); }
                count_records(BufReader::new(f.take(1024 * 1024)))
            }).unwrap_or(0);
        }
    }
    0
}

fn small(path: &Path) -> String {
    let mut raw = String::new();
    if path.is_file() && File::open(path).and_then(|f| f.take(256).read_to_string(&mut raw)).is_ok() {
        raw.trim().to_ascii_lowercase()
    } else {
        String::new()
    }
}

fn lock_state(root: &Path) -> (bool, &'static str) {
    let path = root.join("tmp/er6-projection.lock");
    if !path.exists() { return (false, "Idle"); }
    let value = if path.is_dir() { small(&path.join("owner")) } else { small(&path) };
    let owner = value.split(|c: char| !c.is_ascii_alphanumeric()).find_map(|s| match s {
        "hicar" | "hellocar" => Some("HiCar"),
        "carplay" => Some("CarPlay"),
        _ => None,
    });
    (true, owner.unwrap_or("Unknown"))
}

pub fn collect(root: &Path) -> Snapshot {
    let net = root.join("sys/class/net/wwan0");
    let (lock_present, owner) = lock_state(root);
    let mut state = Snapshot {
        transport_selected: "unknown",
        wired_tcp_accept: false,
        media_live: false,
        fps: None,
        kbps: None,
        mic_phase: "Unknown",
        trusted_peers: peer_count(root),
        operstate: match small(&net.join("operstate")).as_str() {
            "up" => "up",
            "down" => "down",
            "dormant" => "dormant",
            "lowerlayerdown" => "lowerlayerdown",
            "notpresent" => "notpresent",
            "testing" => "testing",
            _ => "unknown",
        },
        carrier: match small(&net.join("carrier")).as_str() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        },
        lock_present,
        owner,
        events: Vec::new(),
    };
    let bytes = tail(root).unwrap_or_default();
    let log = String::from_utf8_lossy(&bytes);
    let mut recent = std::collections::VecDeque::with_capacity(40);
    for line in log.lines() {
        let event = Event::parse(line);
        if let Some(value) = event.transport { state.transport_selected = value; }
        if let Some(value) = event.wired { state.wired_tcp_accept = value; }
        if let Some(value) = event.media { state.media_live = value; }
        if event.stats { state.fps = event.fps; state.kbps = event.kbps; }
        if let Some(value) = event.mic { state.mic_phase = value; }
        if recent.len() == 40 { recent.pop_front(); }
        recent.push_back(event.sanitized());
    }
    state.events = recent.into();
    state
}

fn nullable<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "null".into(), |v| v.to_string())
}

fn quote(value: &str) -> String {
    use std::fmt::Write;
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0'..='\u{1f}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Snapshot {
    pub fn events_json(&self) -> String {
        let lines: Vec<_> = self.events.iter().map(|s| quote(s)).collect();
        format!("[{}]", lines.join(","))
    }

    pub fn json(&self) -> String {
        format!(
            concat!(
                "{{\"transport_selected\":{},\"wired_tcp_accept\":{},\"media_live\":{},",
                "\"bridge_stats\":{{\"fps\":{},\"kbps\":{}}},\"mic_phase\":{},",
                "\"trusted_peers\":{},\"wwan0\":{{\"operstate\":{},\"carrier\":{}}},",
                "\"projection_lock\":{{\"present\":{},\"owner\":{}}}}}"
            ),
            quote(self.transport_selected), self.wired_tcp_accept, self.media_live,
            nullable(self.fps), nullable(self.kbps), quote(self.mic_phase),
            nullable((self.trusted_peers < 100_000).then_some(self.trusted_peers)),
            quote(self.operstate), nullable(self.carrier),
            self.lock_present, quote(self.owner)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_peers() { assert_eq!(count_records(&b""[..]).unwrap(), 0); }
    #[test]
    fn peer_boundaries() {
        let input = BufReader::with_capacity(2, &b" # x\r\none\n \n two"[..]);
        assert_eq!(count_records(input).unwrap(), 2);
    }
    #[test]
    fn peer_identifier_count_only() {
        let input = ["ad"; 6].join(":");
        assert_eq!(count_records(input.as_bytes()).unwrap(), 1);
    }
    #[test]
    fn json_escape() { assert_eq!(quote("\n\"\\"), "\"\\u000a\\\"\\\\\""); }
    #[test]
    fn null_stats() { assert_eq!(nullable(None::<u32>), "null"); }
}
