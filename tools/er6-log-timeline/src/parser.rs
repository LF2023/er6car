#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clock { Wall, Syslog, Relative, Unknown }

impl Clock {
    pub fn name(self) -> &'static str {
        match self { Self::Wall => "utc", Self::Syslog => "yearless", Self::Relative => "relative", Self::Unknown => "unknown" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp { pub clock: Clock, pub ms: i64, pub year: Option<i64>, pub relative: Option<i64> }

fn digits(s: &str) -> Option<i64> {
    s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok()).flatten()
}

fn fraction(s: &str) -> Option<i64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) { return None }
    Some(s.bytes().take(3).zip([100, 10, 1]).map(|(b, m)|i64::from(b - b'0') * m).sum())
}

fn relative(s: &str) -> Option<i64> {
    if let Some(v) = s.strip_prefix("ms=") {
        let n = v.split([' ', '\t', ']', ',']).next()?;
        return digits(n).filter(|&v| v <= 1_000_000_000_000);
    }
    let v = s.strip_prefix('[')?.split_once(']')?.0.trim();
    if v.starts_with("ms=") { return relative(v) }
    let (secs, frac) = v.split_once('.')?;
    Some(digits(secs).filter(|&n| n <= 1_000_000_000)? * 1000 + fraction(frac)?)
}

fn time(s: &str) -> Option<i64> {
    let (base, frac) = s.split_once('.').unwrap_or((s, "0"));
    if base.len() != 8 || base.get(2..3)? != ":" || base.get(5..6)? != ":" { return None }
    let (h, m, t) = (digits(base.get(..2)?)?, digits(base.get(3..5)?)?, digits(base.get(6..)?)?);
    if h > 23 || m > 59 || t > 59 { return None }
    Some(((h * 60 + m) * 60 + t) * 1000 + fraction(frac)?)
}

const DAY: i64 = 86_400_000;
fn day(year: i64, month: i64, date: i64) -> Option<i64> {
    let y = year - 1;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [31, 28 + i64::from(leap), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&month) || !(1..=lengths[month as usize - 1]).contains(&date) { return None }
    let before = 365 * y + y / 4 - y / 100 + y / 400;
    Some((before - 719162 + lengths[..month as usize - 1].iter().sum::<i64>() + date - 1) * DAY)
}

// A leap year gives yearless Feb 29 a distinct position.
pub fn with_year(ms: i64, year: i64) -> Option<i64> {
    let offset = ms - day(2000, 1, 1)?;
    if !(0..366 * DAY).contains(&offset) { return None }
    let mut month = 12;
    while day(2000, month, 1)? > ms { month -= 1; }
    let date = (ms - day(2000, month, 1)?) / DAY + 1;
    Some(day(year, month, date)? + offset % DAY)
}

pub fn parse(line: &str) -> Option<Stamp> {
    // Accept logger prefixes such as "[INFO] ms=42", but never use
    // embedded latency fields (duration_ms=...) as a clock.
    parse_prefix(line).or_else(|| {
        let (prefix, rest) = line.trim_start().split_once(char::is_whitespace)?;
        match prefix.trim_matches(['[', ']']).to_ascii_lowercase().as_str() {
            "trace" | "debug" | "info" | "warn" | "error" | "notice" | "kernel:" => parse_prefix(rest),
            _ => None,
        }
    })
}

fn parse_prefix(line: &str) -> Option<Stamp> {
    let s = line.trim_start();
    if let Some(ms) = relative(s) { return Some(Stamp { clock: Clock::Relative, ms, year: None, relative: Some(ms) }) }
    let s = s.trim_start_matches('[');
    let (clock, year, base, rest) = if s.get(4..5) == Some("-") && s.get(7..8) == Some("-") {
        let y = digits(s.get(..4)?)?;
        if y == 0 || !matches!(s.get(10..11)?, "T"|" ") { return None }
        (Clock::Wall, Some(y), day(y, digits(s.get(5..7)?)?, digits(s.get(8..10)?)?)?, s.get(11..)?)
    } else {
        let month = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split_whitespace().position(|m| Some(m) == s.get(..3))? as i64 + 1;
        let (d, rest) = s.get(3..)?.trim_start().split_once(' ')?;
        (Clock::Syslog, None, day(2000, month, digits(d)?)?, rest.trim_start())
    };
    let end = rest.find([' ', '\t', ']']).unwrap_or(rest.len());
    let token = rest[..end].trim_end_matches('Z');
    let (t, zone) = match token.find(['+', '-']) {
        Some(i) => {
            let z = token[i + 1..].replace(':', "");
            if z.len() != 4 { return None }
            let h = digits(z.get(..2)?)?;
            let m = digits(z.get(2..)?)?;
            if h > 23 || m > 59 { return None }
            (&token[..i], (h * 60 + m) * 60000 * if token.as_bytes()[i] == b'+' { 1 } else { -1 })
        }
        None => (token, 0)
    };
    Some(Stamp { clock, year, ms: base + time(t)? - zone, relative: relative(rest[end..].trim_start_matches(']').trim_start()) })
}
