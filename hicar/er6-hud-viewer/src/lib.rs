#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LIMIT: usize = 32 * 1024;
const HEADER_LIMIT: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(2);

type Object = BTreeMap<String, Value>;
enum Value {
    Null,
    Bool(bool),
    Text(String),
    Number(u64),
    Object(Object),
    Other,
}

// Keep unknown fields out of the output, but validate their JSON syntax too.
struct Parser<'a>(&'a str);

impl Parser<'_> {
    fn eat(&mut self, token: &str) -> bool {
        if let Some(rest) = self.0.strip_prefix(token) {
            self.0 = rest;
            true
        } else {
            false
        }
    }

    fn space(&mut self) {
        self.0 = self.0.trim_start_matches(&[' ', '\t', '\n', '\r'][..]);
    }

    fn next(&mut self) -> Option<char> {
        let c = self.0.chars().next()?;
        self.0 = &self.0[c.len_utf8()..];
        Some(c)
    }

    fn hex(&mut self) -> Option<u32> {
        let mut n = 0;
        for _ in 0..4 {
            n = n * 16 + self.next()?.to_digit(16)?;
        }
        Some(n)
    }

    fn string(&mut self) -> Option<String> {
        self.eat("\"").then_some(())?;
        let mut out = String::new();
        loop {
            let c = match self.next()? {
                '"' => return Some(out),
                '\\' => match self.next()? {
                    c @ ('/' | '"' | '\\') => c,
                    'b' => '\x08',
                    'f' => '\x0c',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'u' => {
                        let mut cp = self.hex()?;
                        if (0xd800..=0xdbff).contains(&cp) {
                            self.eat("\\u").then_some(())?;
                            let low = self.hex()?;
                            if !(0xdc00..=0xdfff).contains(&low) {
                                return None;
                            }
                            cp = 0x10000 + ((cp - 0xd800) << 10) + low - 0xdc00;
                        }
                        char::from_u32(cp)?
                    }
                    _ => return None,
                },
                c if c < ' ' => return None,
                c => c,
            };
            out.push(c);
        }
    }

    fn digits(&mut self) -> Option<()> {
        let before = self.0.len();
        self.0 = self.0.trim_start_matches(|c: char| c.is_ascii_digit());
        (self.0.len() < before).then_some(())
    }

    fn number(&mut self) -> Option<Value> {
        let start = self.0;
        self.eat("-");
        if !self.eat("0") {
            self.digits()?;
        }
        if self.eat(".") {
            self.digits()?;
        }
        if self.eat("E") || self.eat("e") {
            if !self.eat("+") {
                self.eat("-");
            }
            self.digits()?;
        }
        let raw = &start[..start.len() - self.0.len()];
        Some(raw.parse().map(Value::Number).unwrap_or(Value::Other))
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > 16 {
            return None;
        }
        self.space();
        if self.eat("{") {
            let mut map = Object::new();
            self.space();
            if !self.eat("}") {
                loop {
                    self.space();
                    let key = self.string()?;
                    self.space();
                    self.eat(":").then_some(())?;
                    if map.insert(key, self.value(depth + 1)?).is_some() {
                        return None;
                    }
                    self.space();
                    if self.eat("}") {
                        break;
                    }
                    self.eat(",").then_some(())?;
                }
            }
            Some(Value::Object(map))
        } else if self.eat("[") {
            self.space();
            if !self.eat("]") {
                loop {
                    self.value(depth + 1)?;
                    self.space();
                    if self.eat("]") {
                        break;
                    }
                    self.eat(",").then_some(())?;
                }
            }
            Some(Value::Other)
        } else if self.eat("true") {
            Some(Value::Bool(true))
        } else if self.eat("false") {
            Some(Value::Bool(false))
        } else if self.eat("null") {
            Some(Value::Null)
        } else if self.0.starts_with('"') {
            self.string().map(Value::Text)
        } else {
            self.number()
        }
    }
}

fn number(obj: &Object, key: &str) -> Option<u64> {
    match obj.get(key)? {
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

fn boolean(obj: &Object, key: &str) -> Option<bool> {
    match obj.get(key)? {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

fn text(obj: &Object, key: &str) -> Option<String> {
    match obj.get(key)? {
        Value::Text(s) => Some(s.chars().map(|c| {
            if c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                ' '
            } else {
                c
            }
        }).collect()),
        _ => None,
    }
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Media {
    title: String,
    artist: String,
    album: String,
    playing: bool,
    duration: u64,
    position: u64,
}

struct Nav {
    road: String,
    distance: u64,
    remaining: u64,
    seconds: u64,
    turn: u64,
    active: bool,
}

#[derive(Default)]
pub struct Snapshot {
    media: Option<Media>,
    nav: Option<Nav>,
    epoch: u64,
    updated: u64,
    stale: bool,
    reason: Option<&'static str>,
}

impl Snapshot {
    fn idle(reason: &'static str) -> Self {
        Self { stale: true, reason: Some(reason), ..Self::default() }
    }

    fn parse(input: &str, now: u64) -> Option<Self> {
        let mut parser = Parser(input);
        let root = match parser.value(0)? {
            Value::Object(obj) => obj,
            _ => return None,
        };
        parser.space();
        if !parser.0.is_empty() {
            return None;
        }
        let updated = number(&root, "updated_unix_s")?;
        let epoch = number(&root, "session_epoch")?;
        let media = match root.get("media") {
            None | Some(Value::Null) => None,
            Some(Value::Object(m)) => Some(Media {
                title: text(m, "title")?,
                artist: text(m, "artist")?,
                album: text(m, "album")?,
                playing: boolean(m, "playing")?,
                duration: number(m, "duration_ms")?,
                position: number(m, "position_ms")?,
            }),
            _ => return None,
        };
        let nav = match root.get("nav") {
            None | Some(Value::Null) => None,
            Some(Value::Object(n)) => Some(Nav {
                road: text(n, "next_road")?,
                distance: number(n, "distance_m")?,
                remaining: number(n, "remaining_m")?,
                seconds: number(n, "remaining_s")?,
                turn: number(n, "turn_type")?,
                active: boolean(n, "active")?,
            }),
            _ => return None,
        };
        Some(Self {
            media, nav, epoch, updated,
            stale: now.abs_diff(updated) > 30,
            reason: None,
        })
    }

    fn active(&self) -> bool {
        self.media.is_some() || matches!(&self.nav, Some(n) if n.active)
    }

    pub fn json(&self) -> String {
        if let Some(reason) = self.reason {
            return format!(r#"{{"active":false,"stale":true,"reason":{}}}"#, quote(reason));
        }
        let media = self.media.as_ref().map_or_else(|| "null".into(), |m| format!(
            r#"{{"title":{},"artist":{},"album":{},"playing":{},"duration_ms":{},"position_ms":{}}}"#,
            quote(&m.title), quote(&m.artist), quote(&m.album), m.playing, m.duration, m.position
        ));
        let nav = self.nav.as_ref().map_or_else(|| "null".into(), |n| format!(
            r#"{{"next_road":{},"distance_m":{},"remaining_m":{},"remaining_s":{},"turn_type":{},"active":{}}}"#,
            quote(&n.road), n.distance, n.remaining, n.seconds, n.turn, n.active
        ));
        format!(
            r#"{{"active":{},"stale":{},"session_epoch":{},"updated_unix_s":{},"media":{media},"nav":{nav}}}"#,
            self.active(), self.stale, self.epoch, self.updated
        )
    }

    pub fn summary(&self) -> String {
        if let Some(reason) = self.reason {
            return format!("空闲 · 数据不可用（{reason}）");
        }
        let state = if self.active() { "投屏中" } else { "空闲" };
        let age = if self.stale { "数据已过期" } else { "数据正常" };
        let mut out = format!("{state} · {age} · 会话 {}", self.epoch);
        if let Some(m) = &self.media {
            let play = if m.playing { "播放" } else { "暂停" };
            out.push_str(&format!("\n{play}  {} — {}  {} / {} 秒",
                m.title, m.artist, m.position / 1000, m.duration / 1000));
        }
        if let Some(n) = &self.nav {
            if n.active {
                out.push_str(&format!("\n导航  {} 米后进入{}，剩余 {} 米，预计 {} 秒后到达",
                    n.distance, n.road, n.remaining, n.seconds));
            }
        }
        out
    }
}

pub fn load(path: &Path) -> Snapshot {
    // Avoid opening a named pipe or device as a snapshot.
    if matches!(path.metadata(), Ok(meta) if !meta.is_file()) {
        return Snapshot::idle("unreadable");
    }
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Snapshot::idle("missing"),
        Err(_) => return Snapshot::idle("unreadable"),
    };
    let size = match file.metadata() {
        Ok(meta) if meta.is_file() => meta.len(),
        _ => return Snapshot::idle("unreadable"),
    };
    if size > LIMIT as u64 {
        return Snapshot::idle("oversized");
    }
    let mut bytes = Vec::with_capacity(size as usize);
    if (&file).take(LIMIT as u64).read_to_end(&mut bytes).is_err() {
        return Snapshot::idle("unreadable");
    }
    match file.metadata() {
        Ok(meta) if meta.len() > LIMIT as u64 => return Snapshot::idle("oversized"),
        Ok(meta) if meta.len() == bytes.len() as u64 => {}
        _ => return Snapshot::idle("unreadable"),
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    std::str::from_utf8(&bytes).ok()
        .and_then(|s| Snapshot::parse(s, now))
        .unwrap_or_else(|| Snapshot::idle("corrupt"))
}

fn route(header: &[u8], path: &Path) -> (&'static str, &'static str, String) {
    let bad = ("400 Bad Request", "text/plain", String::new());
    let line = header.split(|&b| b == b'\n').next().unwrap_or_default();
    let line = match std::str::from_utf8(line) {
        Ok(s) => s.trim_end_matches('\r'),
        Err(_) => return bad,
    };
    let mut parts = line.split(' ');
    let target = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some("GET"), Some(target), Some("HTTP/1.1" | "HTTP/1.0"), None) => target,
        (Some(method), Some(_), Some(_), None) if method != "GET" => {
            return ("405 Method Not Allowed", "text/plain", String::new());
        }
        _ => return bad,
    };
    match target.split('?').next() {
        Some("/healthz") => ("200 OK", "application/json", r#"{"ok":true}"#.into()),
        Some("/api/metadata") => ("200 OK", "application/json", load(path).json()),
        Some("/") => ("200 OK", "text/html", include_str!("hud.html").into()),
        _ => ("404 Not Found", "text/plain", String::new()),
    }
}

pub fn serve_connection(mut stream: TcpStream, path: &Path) -> io::Result<()> {
    let mut header = [0; HEADER_LIMIT];
    let mut used: usize = 0;
    let start = Instant::now();
    let (status, mime, body) = loop {
        let remaining = TIMEOUT.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(());
        }
        stream.set_read_timeout(Some(remaining))?;
        let count = stream.read(&mut header[used..])?;
        if count == 0 {
            return Ok(());
        }
        let offset = used.saturating_sub(3);
        used += count;
        if header[offset..used].windows(4).any(|w| w == b"\r\n\r\n") {
            break route(&header[..used], path);
        }
        if used == HEADER_LIMIT {
            break ("431 Request Header Fields Too Large", "text/plain", String::new());
        }
    };
    let allow = if status.starts_with("405") { "Allow: GET\r\n" } else { "" };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\n\
         Content-Security-Policy: default-src 'none'; connect-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'\r\n\
         {allow}\r\n{body}", body.len()
    );
    let mut pending = response.as_bytes();
    let start = Instant::now();
    while !pending.is_empty() {
        let remaining = TIMEOUT.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(());
        }
        stream.set_write_timeout(Some(remaining))?;
        let written = stream.write(pending)?;
        if written == 0 {
            return Ok(());
        }
        pending = &pending[written..];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SAMPLE: &str = r#"{
        "media":{"title":"晴天","artist":"甲","album":"乙","playing":true,
                 "duration_ms":210000,"position_ms":45000},
        "nav":{"next_road":"人民路","distance_m":320,"remaining_m":4500,
               "remaining_s":600,"turn_type":2,"active":true},
        "session_epoch":2,"updated_unix_s":100
    }"#;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static ID: AtomicUsize = AtomicUsize::new(0);
            let dir = PathBuf::from(format!(".hud-test-{}-{}",
                std::process::id(), ID.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&dir).unwrap();
            Self(dir.join("snapshot"))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            let _ = fs::remove_file(self.0.with_extension("new"));
            let _ = fs::remove_dir(self.0.parent().unwrap());
        }
    }

    fn idle(path: &Path, reason: &str) {
        let snapshot = load(path);
        assert_eq!(snapshot.reason, Some(reason));
        assert!(!snapshot.active());
        assert!(snapshot.stale);
        assert_eq!(snapshot.json(), format!(
            r#"{{"active":false,"stale":true,"reason":"{reason}"}}"#
        ));
    }

    #[test]
    fn missing_snapshot() {
        idle(&Fixture::new().0, "missing");
    }

    #[test]
    fn corrupt_snapshot() {
        let f = Fixture::new();
        for bytes in [&b""[..], b"{", b"{}", b"\xff", b"null", b"[]"] {
            fs::write(&f.0, bytes).unwrap();
            idle(&f.0, "corrupt");
        }
    }

    #[test]
    fn size_boundary() {
        let f = Fixture::new();
        let mut data = SAMPLE.to_owned();
        data.push_str(&" ".repeat(LIMIT - data.len()));
        fs::write(&f.0, &data).unwrap();
        assert!(load(&f.0).active());
        data.push(' ');
        fs::write(&f.0, data).unwrap();
        idle(&f.0, "oversized");
    }

    #[test]
    fn reopens_after_rename() {
        let f = Fixture::new();
        fs::write(&f.0, SAMPLE).unwrap();
        assert!(load(&f.0).active());
        let next = f.0.with_extension("new");
        fs::write(&next, SAMPLE.replace("晴天", "雨天")).unwrap();
        fs::rename(next, &f.0).unwrap();
        assert!(load(&f.0).summary().contains("雨天"));
    }

    #[test]
    fn valid_snapshot_and_summary() {
        let s = Snapshot::parse(SAMPLE, 100).unwrap();
        assert!(s.active());
        assert!(!s.stale);
        assert_eq!(s.epoch, 2);
        assert!(s.summary().contains("晴天 — 甲  45 / 210 秒"));
        assert!(s.summary().contains("320 米后进入人民路"));
        let json = s.json();
        assert!(json.contains(r#""active":true,"stale":false"#));
        assert!(json.contains(r#""remaining_s":600,"turn_type":2"#));
        assert_eq!(Snapshot::parse(&json, 100).unwrap().json(), json);
    }

    #[test]
    fn freshness_boundary_and_clock_skew() {
        for (now, stale) in [(100, false), (130, false), (131, true), (69, true), (u64::MAX, true)] {
            assert_eq!(Snapshot::parse(SAMPLE, now).unwrap().stale, stale);
        }
    }

    #[test]
    fn null_and_omitted_sections() {
        for extra in ["", r#","media":null,"nav":null"#] {
            let raw = format!(r#"{{"updated_unix_s":100,"session_epoch":1{extra}}}"#);
            let s = Snapshot::parse(&raw, 100).unwrap();
            assert!(!s.active());
            assert!(!s.stale);
            assert!(s.json().contains(r#""media":null,"nav":null"#));
        }
    }

    #[test]
    fn sanitizes_strings_and_ignores_unknown_fields() {
        let input = SAMPLE.replace("晴天", r#"</script>&\"\\\n\u001b\uD83D\uDE80"#)
            .replace("\"nav\"", r#""private":[-1.2e+3,{"secret":true}],"nav""#);
        let s = Snapshot::parse(&input, 100).unwrap();
        let json = s.json();
        assert!(json.contains(r#"\u003c/script\u003e\u0026\"\\  🚀"#));
        assert!(!json.contains("secret"));
        assert!(!json.chars().any(char::is_control));
        assert!(!s.summary().contains('\x1b'));
        assert_eq!(s.summary().lines().count(), 3);
        assert_eq!(Snapshot::parse(&json, 100).unwrap().json(), json);
    }

    #[test]
    fn rejects_malformed_json_and_schema() {
        for bad in [
            SAMPLE.replace("晴天", r#"\uD800"#),
            SAMPLE.replace("晴天", r#"\uDC00"#),
            SAMPLE.replace("晴天", "a\nb"),
            SAMPLE.replace("晴天", r#"\q"#),
            SAMPLE.replace("210000", "0210000"),
            SAMPLE.replace("210000", "-1"),
            SAMPLE.replace("210000", "18446744073709551616"),
            SAMPLE.replace("true", "\"true\""),
            SAMPLE.replace("\"nav\"", "\"media\""),
            SAMPLE.replace("100", "100,"),
            format!("{SAMPLE} trailing"),
            SAMPLE.replace("100", &"[".repeat(30000)),
        ] {
            assert!(Snapshot::parse(&bad, 100).is_none());
        }
    }
}
