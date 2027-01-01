#![forbid(unsafe_code)]

//! Bounded, offline ER6 log analysis. No raw lines are retained in reports.

use std::fs::File;
use std::io::{self, BufRead, BufReader, ErrorKind};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Log {
    Consumer,
    Hellocar,
    Audio,
}

macro_rules! bridge_metrics {
    ($($key:ident),+ $(,)?) => {
        #[derive(Default, Debug)]
        pub struct BridgeStats {
            $(pub $key: Option<u64>,)+
        }

        impl BridgeStats {
            fn parse(line: &str) -> Option<Self> {
                let stats = Self {
                    $($key: number(line, stringify!($key)),)+
                };
                if $(stats.$key.is_some())||+ { Some(stats) } else { None }
            }

            fn fields(&self) -> Vec<(&'static str, Option<u64>)> {
                vec![$((stringify!($key), self.$key)),+]
            }
        }
    };
}

bridge_metrics!(
    session_epoch, video_frames, key_frames, video_gaps, audio_frames,
    pcm_blocks, audio_lost, audio_duplicates, audio_resets, audio_streams,
    mix_late, clock_rtt_us, rejected, reconnects, microphone_packets,
);

#[derive(Default, Debug)]
pub struct Report {
    pub files_read: u64,
    pub oversized_lines: u64,
    pub privacy_redaction_warnings: u64,
    started_audio: Option<String>,
    pub rate: Option<u64>,
    pub buffer_size: Option<u64>,
    pub period_size: Option<u64>,
    pub start_threshold: Option<u64>,
    pub fallback_plain_48k: bool,
    pub playback_xruns: u64,
    pub pause_gap_xruns: u64,
    pub playback_min_ms: Option<f64>,
    pub playback_max_ms: Option<f64>,
    pub pipeline_blocked_restart: u64,
    pub fallback_videoconvert: u64,
    pub video_playing: u64,
    pub video_prerolled: u64,
    pub video_error: u64,
    pub mic_streaming: u64,
    pub bridge_stats: BridgeStats,
    pub bluetooth_reconnect_failed: u64,
    pub sdp_failed: u64,
    pub peer_generation: u64,
    generation: Option<String>,
    pub hicar_major: Option<u64>,
    pub auth_next_gen_hint: u64,
    pub business20_hold: u64,
    pub business20_released: u64,
    pub business20_dropped: u64,
    pub phone_metadata: u64,
    pub route: Option<i64>,
    pub mute: Option<i64>,
    pub db: Option<i64>,
}

pub fn analyze_dir(dir: impl AsRef<Path>) -> io::Result<Report> {
    let dir = dir.as_ref();
    if !dir.metadata()?.is_dir() {
        return Err(io::Error::new(ErrorKind::InvalidInput, "expected directory"));
    }
    let mut report = Report::default();
    for (name, log) in [
        ("consumer.log", Log::Consumer),
        ("hellocar.log", Log::Hellocar),
        ("audio.log", Log::Audio),
    ] {
        match File::open(dir.join(name)) {
            Ok(file) => report.read_log(log, BufReader::new(file))?,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(report)
}

const LINE_LIMIT: usize = 64 * 1024;

fn sensitive(bytes: &[u8]) -> bool {
    bytes.windows(17).any(|w| {
        let mac = w[2] == b':' && w.iter().enumerate().all(|(i, b)| {
            if i % 3 == 2 { *b == b':' } else { b.is_ascii_hexdigit() }
        });
        mac || (w.iter().any(u8::is_ascii_digit)
            && w.iter().all(|b| matches!(b.to_ascii_uppercase(),
                b'A'..=b'H' | b'J'..=b'N' | b'P' | b'R'..=b'Z' | b'0'..=b'9')))
    })
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

// Accept JSON scalar fields as well as ALSA's "key : value" and key=value.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.match_indices(key).find_map(|(i, _)| {
        if line[..i].ends_with(word) {
            return None;
        }
        let tail = line[i + key.len()..].trim_start_matches('"').trim_start();
        let value = tail.strip_prefix(':').or_else(|| tail.strip_prefix('='))?.trim_start().trim_start_matches('"');
        value.split(|c: char| c.is_whitespace() || ",\"}]);".contains(c))
            .next().filter(|s| !s.is_empty())
    })
}

fn number<T: std::str::FromStr>(line: &str, key: &str) -> Option<T> {
    let raw = field(line, key)?;
    if raw.len() == 17 && sensitive(raw.as_bytes()) { return None; }
    raw.parse().ok()
}

// Reconstruct only known programs, formats and numeric playback parameters.
// Quoted paths, device names, shell fragments and unknown arguments stay local.
fn safe_command(raw: &str) -> String {
    let mut out = Vec::new();
    let mut numeric = false;
    for part in raw.split_whitespace().take(128) {
        let arg = part.trim_start_matches("cmd=").trim_start_matches("command=").trim_matches(&['"', '\'', '[', ']', ','][..]);
        let program = arg.rsplit('/').next().unwrap_or("");
        if matches!(program, "aplay" | "tinyplay" | "gst-launch-1.0" | "paplay" | "ffplay") {
            out.push(program);
        } else if matches!(arg, "-q" | "-t" | "raw" | "-f" | "S16_LE" | "S24_LE" | "S32_LE") {
            out.push(arg);
        } else if numeric && arg.len() <= 10 && arg.parse::<u32>().is_ok() {
            out.push(arg);
        } else if matches!(arg, "-r" | "-c" | "-B" | "-F" | "--buffer-time" | "--period-time") {
            out.push(arg);
            numeric = true;
            continue;
        } else if let Some((key, value)) = arg.split_once('=') {
            if matches!(key, "--buffer-time" | "--period-time" | "--buffer-size" |
                "--period-size" | "--rate" | "--channels" | "--start-delay")
                && value.parse::<i32>().is_ok() && value.len() <= 11
            {
                out.push(arg);
            }
        }
        numeric = false;
    }
    if out.is_empty() { "[已隐藏]".into() } else { out.join(" ") }
}

fn safe_generation(value: &str) -> String {
    match value {
        "legacy" | "next" | "next_gen" | "next-gen" | "next_generation" | "nextgen" | "classic" | "old" |
        "new" | "v1" | "v2" | "gen1" | "gen2" | "unknown" | "business20" => value.into(),
        _ => value.parse::<u32>().map(|n| n.to_string()).unwrap_or_else(|_| "[已隐藏]".into()),
    }
}

impl Report {
    pub fn started_audio(&self) -> Option<&str> {
        self.started_audio.as_deref()
    }

    pub fn generation(&self) -> Option<&str> {
        self.generation.as_deref()
    }

    /// Scan in bounded chunks, retaining 16 bytes across oversized chunks
    /// so a split MAC/VIN still contributes one warning per affected line.
    pub fn read_log(&mut self, log: Log, mut input: impl BufRead) -> io::Result<()> {
        let mut line = Vec::new();
        let mut oversized = false;
        let mut flagged = false;
        loop {
            let buf = input.fill_buf()?;
            let eof = buf.is_empty();
            let chunk = &buf[..buf.len().min(LINE_LIMIT - line.len())];
            let end = chunk.iter().position(|&b| b == b'\n');
            let len = end.unwrap_or(chunk.len());
            line.extend_from_slice(&chunk[..len]);
            input.consume(len + usize::from(end.is_some()));
            if end.is_some() || eof {
                if flagged || sensitive(&line) {
                    self.privacy_redaction_warnings += 1;
                }
                if oversized {
                    self.oversized_lines += 1;
                } else if !line.is_empty() {
                    let text = String::from_utf8_lossy(&line);
                    match log {
                        Log::Consumer => self.consumer(&text),
                        Log::Hellocar => self.hellocar(&text),
                        Log::Audio => self.audio(&text),
                    }
                }
                if eof { break; }
                line.clear();
                oversized = false;
                flagged = false;
            } else if line.len() == LINE_LIMIT {
                oversized = true;
                flagged |= sensitive(&line);
                line.copy_within(LINE_LIMIT - 16.., 0);
                line.truncate(16);
            }
        }
        self.files_read += 1;
        Ok(())
    }

    fn consumer(&mut self, line: &str) {
        if let Some((_, cmd)) = line.rsplit_once("started audio") {
            self.started_audio = Some(safe_command(cmd));
            self.rate = None;
            self.buffer_size = None;
            self.period_size = None;
            self.start_threshold = None;
        }
        self.rate = number(line, "exact rate").or_else(|| number(line, "rate")).or(self.rate);
        self.buffer_size = number(line, "buffer_size").or(self.buffer_size);
        self.period_size = number(line, "period_size").or(self.period_size);
        self.start_threshold = number(line, "start_threshold").or(self.start_threshold);
        self.fallback_plain_48k |= line.contains("fallback_plain_48k");
        self.pipeline_blocked_restart += line.matches("pipeline_blocked_restart").count() as u64;
        self.fallback_videoconvert += line.matches("fallback_videoconvert").count() as u64;
        self.video_playing += line.matches("stage video=playing").count() as u64;
        self.video_prerolled += line.matches("stage video=prerolled").count() as u64;
        self.video_error += line.matches("stage video=error").count() as u64;
        self.mic_streaming += line.matches("stage mic=streaming").count() as u64;
        for tail in line.split("underrun!!! (at least").skip(1) {
            if let Some((raw, _)) = tail.split_once(" ms long)") {
                if let Ok(ms) = raw.trim().parse::<f64>() {
                    if !ms.is_finite() || ms < 0.0 { continue; }
                    if ms >= 500.0 {
                        self.pause_gap_xruns += 1;
                    } else {
                        self.playback_xruns += 1;
                        self.playback_min_ms = Some(self.playback_min_ms.unwrap_or(ms).min(ms));
                        self.playback_max_ms = Some(self.playback_max_ms.unwrap_or(ms).max(ms));
                    }
                }
            }
        }
    }

    fn hellocar(&mut self, line: &str) {
        let line = line.trim();
        if line.starts_with('{') && !valid_json(line) { return; }
        if line.contains("bridge_stats") {
            if let Some(stats) = BridgeStats::parse(line) {
                self.bridge_stats = stats;
            }
        }
        if line.contains("bluetooth_reconnect_failed") {
            self.bluetooth_reconnect_failed += 1;
            self.sdp_failed += u64::from(line.contains("sdp_failed"));
        }
        if line.contains("peer_generation") {
            self.peer_generation += 1;
            self.generation = field(line, "generation").or_else(|| field(line, "peer_generation"))
                .map(safe_generation);
            self.hicar_major = number(line, "hicar_major");
        }
        self.auth_next_gen_hint += u64::from(line.contains("auth_next_gen_hint"));
        if line.contains("business20_hold") {
            self.business20_hold += 1;
            self.business20_released += u64::from(line.contains("released"));
            self.business20_dropped += u64::from(line.contains("dropped"));
        }
        self.phone_metadata += u64::from(line.contains("phone_metadata"));
    }

    fn audio(&mut self, line: &str) {
        if let Some((_, tail)) = line.rsplit_once("actual route=") {
            let route = tail.split_whitespace().next().filter(|s| !sensitive(s.as_bytes()))
                .and_then(|s| s.parse().ok());
            if let (Some(r), Some(m), Some(d)) = (route, number(tail, "mute"), number(tail, "db")) {
                self.route = Some(r);
                self.mute = Some(m);
                self.db = Some(d);
            }
        }
    }

    fn assessment(&self) -> (&'static str, Vec<&'static str>) {
        let mut notes = Vec::new();
        if self.video_error > 0 { notes.push("视频进入错误状态"); }
        if self.pipeline_blocked_restart > 0 { notes.push("管线阻塞并重启"); }
        let failed = !notes.is_empty();
        if self.playback_xruns > 0 { notes.push("播放期间出现音频欠载"); }
        if self.bridge_stats.mix_late.unwrap_or(0) > 0 { notes.push("混音延迟"); }
        if self.bridge_stats.audio_lost.unwrap_or(0) > 0 { notes.push("音频丢包"); }
        if self.fallback_videoconvert > 0 { notes.push("视频转换已回退"); }
        if self.fallback_plain_48k { notes.push("音频已回退到普通 48 kHz"); }
        if self.bluetooth_reconnect_failed > 0 { notes.push("蓝牙重连失败"); }
        if self.business20_dropped > 0 { notes.push("暂存业务数据被丢弃"); }
        if self.privacy_redaction_warnings > 0 { notes.push("原日志疑含 MAC 或 VIN，分享前请脱敏"); }
        if self.oversized_lines > 0 { notes.push("已跳过超长行的指标解析"); }
        if self.video_playing == 0 && self.bridge_stats.video_frames.is_none()
            && self.bridge_stats.audio_frames.is_none() && self.rate.is_none()
            && self.route.is_none() && self.mic_streaming == 0
        {
            notes.push("缺少可用的播放或路由数据");
        }
        if failed {
            ("FAIL", notes)
        } else if notes.is_empty() {
            ("PASS", vec!["已解析指标未见异常"])
        } else {
            ("WARN", notes)
        }
    }

    pub fn verdict(&self) -> &'static str {
        self.assessment().0
    }

    pub fn to_text(&self) -> String {
        let (status, notes) = self.assessment();
        let mut lines = vec![format!("ER6 HiCar {status}  日志数 {}", self.files_read)];
        lines.extend(notes.iter().map(|note| format!("- {note}")));
        lines.push(format!("启动音频 {}", self.started_audio().unwrap_or("-")));
        lines.push(format!(
            "ALSA rate={} buffer_size={} period_size={} start_threshold={} fallback_plain_48k={}",
            show(self.rate), show(self.buffer_size), show(self.period_size),
            show(self.start_threshold), self.fallback_plain_48k
        ));
        lines.push(format!(
            "playback_xruns={} min_ms={} max_ms={} pause_gap_xruns={}",
            self.playback_xruns, show(self.playback_min_ms), show(self.playback_max_ms),
            self.pause_gap_xruns
        ));
        lines.push(format!(
            "pipeline_blocked_restart={} fallback_videoconvert={} video playing={} prerolled={} error={} mic streaming={}",
            self.pipeline_blocked_restart, self.fallback_videoconvert, self.video_playing,
            self.video_prerolled, self.video_error, self.mic_streaming
        ));
        let stats: Vec<_> = self.bridge_stats.fields().into_iter()
            .filter_map(|(k, v)| v.map(|n| format!("{k}={n}"))).collect();
        for row in stats.chunks(5) {
            lines.push(format!("bridge_stats {}", row.join(" ")));
        }
        lines.push(format!(
            "bluetooth_reconnect_failed={} sdp_failed={} peer_generation={} generation={} hicar_major={} auth_next_gen_hint={}",
            self.bluetooth_reconnect_failed, self.sdp_failed, self.peer_generation,
            self.generation().unwrap_or("-"), show(self.hicar_major), self.auth_next_gen_hint
        ));
        lines.push(format!(
            "business20_hold={} released={} dropped={} phone_metadata={}",
            self.business20_hold, self.business20_released, self.business20_dropped, self.phone_metadata
        ));
        lines.push(format!("actual route={} mute={} db={}", show(self.route), show(self.mute), show(self.db)));
        lines.push(format!("privacy_redaction_warnings={} oversized_lines={}",
            self.privacy_redaction_warnings, self.oversized_lines));
        lines.join("\n")
    }

    pub fn to_json(&self) -> String {
        let (status, notes) = self.assessment();
        let notes: Vec<_> = notes.into_iter().map(quote).collect();
        let stats: Vec<_> = self.bridge_stats.fields().into_iter()
            .map(|(k, v)| format!("\"{k}\":{}", optional(v))).collect();
        let mut fields = vec![
            format!("\"verdict\":\"{status}\""),
            format!("\"notes\":[{}]", notes.join(",")),
            format!("\"bridge_stats\":{{{}}}", stats.join(",")),
            format!("\"started_audio\":{}", optional(self.started_audio().map(quote))),
            format!("\"generation\":{}", optional(self.generation().map(quote))),
        ];
        macro_rules! scalars {
            ($($key:ident),+) => {
                $(fields.push(format!("\"{}\":{}", stringify!($key), self.$key));)+
            };
        }
        macro_rules! nullable {
            ($($key:ident),+) => {
                $(fields.push(format!("\"{}\":{}", stringify!($key), optional(self.$key)));)+
            };
        }
        scalars!(files_read, oversized_lines, privacy_redaction_warnings,
            playback_xruns, pause_gap_xruns, pipeline_blocked_restart,
            fallback_videoconvert, fallback_plain_48k, video_playing, video_prerolled,
            video_error, mic_streaming, bluetooth_reconnect_failed, sdp_failed,
            peer_generation, auth_next_gen_hint, business20_hold, business20_released,
            business20_dropped, phone_metadata);
        nullable!(rate, buffer_size, period_size, start_threshold, playback_min_ms,
            playback_max_ms, hicar_major, route, mute, db);
        format!("{{{}}}", fields.join(","))
    }
}

fn show<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".into(), |n| n.to_string())
}

fn optional<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "null".into(), |n| n.to_string())
}

// Only static labels and allowlisted, printable tokens reach this function.
fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

// Validate JSON-lines before accepting even a partial snapshot. Bound recursion
// independently of the input byte limit. No dynamic object tree is needed.
fn valid_json(line: &str) -> bool {
    fn string(s: &mut &[u8]) -> bool {
        if !take(s, b'"') { return false; }
        while let Some((&b, rest)) = s.split_first() {
            *s = rest;
            match b {
                b'"' => return true,
                0..=31 => return false,
                b'\\' => {
                    if take(s, b'u') {
                        if s.len() < 4 || !s[..4].iter().all(u8::is_ascii_hexdigit) {
                            return false;
                        }
                        *s = &s[4..];
                    } else if matches!(s.first(), Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't')) {
                        *s = &s[1..];
                    } else {
                        return false;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn take(s: &mut &[u8], b: u8) -> bool {
        if s.first() != Some(&b) { return false; }
        *s = &s[1..];
        true
    }

    fn ws(s: &mut &[u8]) {
        while matches!(s.first(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            *s = &s[1..];
        }
    }

    fn digits(s: &mut &[u8]) -> bool {
        let n = s.iter().take_while(|c| c.is_ascii_digit()).count();
        *s = &s[n..];
        n > 0
    }

    fn value(s: &mut &[u8], depth: usize) -> bool {
        if depth > 32 { return false; }
        ws(s);
        match s.first() {
            Some(b'"') => string(s),
            Some(b'{' | b'[') => {
                let object = s[0] == b'{';
                let end = if object { b'}' } else { b']' };
                *s = &s[1..];
                ws(s);
                if take(s, end) { return true; }
                loop {
                    if object {
                        ws(s);
                        if !string(s) { return false; }
                        ws(s);
                        if !take(s, b':') { return false; }
                    }
                    if !value(s, depth + 1) { return false; }
                    ws(s);
                    if take(s, end) { return true; }
                    if !take(s, b',') { return false; }
                }
            }
            Some(b'-' | b'0'..=b'9') => {
                take(s, b'-');
                if !take(s, b'0') && !digits(s) { return false; }
                if take(s, b'.') && !digits(s) { return false; }
                if take(s, b'e') || take(s, b'E') {
                    if !take(s, b'-') { take(s, b'+'); }
                    return digits(s);
                }
                true
            }
            _ => {
                for literal in ["true", "false", "null"] {
                    if s.starts_with(literal.as_bytes()) {
                        *s = &s[literal.len()..];
                        return true;
                    }
                }
                false
            }
        }
    }

    let mut bytes = line.as_bytes();
    let ok = value(&mut bytes, 0);
    ws(&mut bytes);
    ok && bytes.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(log: Log, text: &str) -> Report {
        let mut report = Report::default();
        report.read_log(log, text.as_bytes()).unwrap();
        report
    }

    #[test]
    fn consumer_160ms_buffer_and_pause() {
        let r = parse(Log::Consumer, "\
[consumer] started audio: /usr/bin/aplay -q -t raw -f S16_LE -r 48000 -c 2 --buffer-time=160000
  rate         : 44100
  exact rate   : 48000 (48000/1)
  buffer_size  : 7680
  period_size  : 1920
  start_threshold  : 7680
underrun!!! (at least 80.000 ms long)
underrun!!! (at least 3128.5 ms long)");
        assert_eq!(r.started_audio(), Some("aplay -q -t raw -f S16_LE -r 48000 -c 2 --buffer-time=160000"));
        assert_eq!(r.rate, Some(48000));
        assert_eq!(r.buffer_size, Some(7680));
        assert_eq!(r.period_size, Some(1920));
        assert_eq!(r.start_threshold, Some(7680));
        assert_eq!((r.playback_xruns, r.pause_gap_xruns), (1, 1));
        assert_eq!((r.playback_min_ms, r.playback_max_ms), (Some(80.0), Some(80.0)));
        assert_eq!(r.verdict(), "WARN");
    }

    #[test]
    fn boundary_and_multiple_underruns() {
        let r = parse(Log::Consumer, "underrun!!! (at least 499.9 ms long) underrun!!! (at least 500 ms long)
underrun!!! (at least 0.5 ms long)");
        assert_eq!((r.playback_xruns, r.pause_gap_xruns), (2, 1));
        assert_eq!((r.playback_min_ms, r.playback_max_ms), (Some(0.5), Some(499.9)));
    }

    #[test]
    fn pause_alone_is_not_playback_jitter() {
        let r = parse(Log::Consumer, "stage video=playing\nunderrun!!! (at least 3128 ms long)");
        assert_eq!(r.verdict(), "PASS");
        assert_eq!(r.playback_min_ms, None);
    }

    #[test]
    fn fallbacks_restarts_and_stages() {
        let r = parse(Log::Consumer, "fallback_plain_48k\nfallback_videoconvert
pipeline_blocked_restart\nstage video=prerolled\nstage video=playing
stage video=playing\nstage video=error\nstage mic=streaming");
        assert!(r.fallback_plain_48k);
        assert_eq!((r.fallback_videoconvert, r.pipeline_blocked_restart), (1, 1));
        assert_eq!((r.video_prerolled, r.video_playing, r.video_error, r.mic_streaming), (1, 2, 1, 1));
        assert_eq!(r.verdict(), "FAIL");
    }

    #[test]
    fn last_command_resets_stale_parameters() {
        let r = parse(Log::Consumer, "started audio aplay\nbuffer_size=400\nstarted audio tinyplay\nrate=44100");
        assert_eq!(r.started_audio(), Some("tinyplay"));
        assert_eq!(r.rate, Some(44100));
        assert_eq!(r.buffer_size, None);
    }

    #[test]
    fn bridge_all_fields() {
        let r = parse(Log::Hellocar, r#"{"event":"bridge_stats","session_epoch":1,"video_frames":2,"key_frames":3,"video_gaps":4,"audio_frames":5,"pcm_blocks":6,"audio_lost":7,"audio_duplicates":8,"audio_resets":9,"audio_streams":10,"mix_late":11,"clock_rtt_us":12,"rejected":13,"reconnects":14,"microphone_packets":15}"#);
        for (index, (key, value)) in r.bridge_stats.fields().iter().enumerate() {
            assert_eq!(*value, Some(index as u64 + 1), "{key}");
        }
        assert_eq!(r.verdict(), "WARN");
        assert!(r.to_text().contains("混音延迟"));
        assert!(r.to_text().contains("音频丢包"));
    }

    #[test]
    fn last_snapshot_is_not_merged() {
        let r = parse(Log::Hellocar, r#"{"event":"bridge_stats","audio_lost":8}
{"bridge_stats": {"audio_frames": 133, "mix_late":0}}
{"event":"bridge_stats","mix_late":9,}"#);
        assert_eq!(r.bridge_stats.audio_frames, Some(133));
        assert_eq!(r.bridge_stats.audio_lost, None);
        assert_eq!(r.verdict(), "PASS");
    }

    #[test]
    fn rfcomm_media_and_metadata() {
        let r = parse(Log::Hellocar, r#"[rfcomm] bluetooth_reconnect_failed reason=sdp_failed
[rfcomm] bluetooth_reconnect_failed reason=timeout
[rfcomm] sdp_failed
[rfcomm] peer_generation generation=legacy hicar_major=1
{"event":"peer_generation","generation":"next_gen","hicar_major":2}
[rfcomm] auth_next_gen_hint
[media] business20_hold released
[media] business20_hold_dropped
{"event":"phone_metadata"}
[rfcomm] phone_metadata"#);
        assert_eq!((r.bluetooth_reconnect_failed, r.sdp_failed), (2, 1));
        assert_eq!((r.peer_generation, r.generation(), r.hicar_major), (2, Some("next_gen"), Some(2)));
        assert_eq!((r.auth_next_gen_hint, r.phone_metadata), (1, 2));
        assert_eq!((r.business20_hold, r.business20_released, r.business20_dropped), (2, 1, 1));
    }

    #[test]
    fn audio_last_complete_route() {
        let r = parse(Log::Audio, "actual route=1 mute=1 db=-5\n[volume] actual route=3 mute=0 db=214\nactual route=9 mute=1");
        assert_eq!((r.route, r.mute, r.db), (Some(3), Some(0), Some(214)));
    }

    #[test]
    fn privacy_all_sources() {
        let mut r = parse(Log::Consumer, "started audio aplay -D AA:bb:CC:dd:00:11 token=secret-key");
        r.read_log(Log::Hellocar, &b"[rfcomm] peer_generation generation=LSJW74090MS123456"[..]).unwrap();
        r.read_log(Log::Audio, &b"vin=lsjw74090ms123456 mac=01:23:45:67:89:AB"[..]).unwrap();
        assert_eq!(r.privacy_redaction_warnings, 3);
        for output in [r.to_text(), r.to_json()] {
            for secret in ["AA:bb", "secret-key", "LSJW", "lsjw", "01:23", "token="] {
                assert!(!output.contains(secret));
            }
        }
    }

    #[test]
    fn oversized_line_scans_across_chunks_and_recovers() {
        let input = format!("{}aa:bb:cc:dd:ee:ff stage video=error\nstage video=playing", " ".repeat(LINE_LIMIT - 5));
        let mut r = Report::default();
        r.read_log(Log::Consumer, BufReader::with_capacity(7, input.as_bytes())).unwrap();
        assert_eq!((r.oversized_lines, r.privacy_redaction_warnings), (1, 1));
        assert_eq!((r.video_error, r.video_playing), (0, 1));
    }

    #[test]
    fn corrupt_lines_and_nonfinite_xruns() {
        let mut r = parse(Log::Consumer, "underrun!!! (at least NaN ms long)
underrun!!! (at least -2 ms long)\nunderrun!!! (at least inf ms long)\nrate=?");
        r.read_log(Log::Hellocar, &b"\xff\n{\"event\":\"bridge_stats\",\"audio_frames\":10\n"[..]).unwrap();
        assert_eq!((r.playback_xruns, r.pause_gap_xruns), (0, 0));
        assert_eq!(r.bridge_stats.audio_frames, None);
        assert_eq!(r.verdict(), "WARN");
        assert!(valid_json(&r.to_json()));
    }

    #[test]
    fn missing_files_and_partial_directory() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("er6-log-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let empty = analyze_dir(&dir).unwrap();
        let path = dir.join("audio.log");
        std::fs::write(&path, "actual route=3 mute=0 db=214").unwrap();
        let partial = analyze_dir(&dir).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        assert_eq!(empty.files_read, 0);
        assert_eq!(empty.verdict(), "WARN");
        assert_eq!((partial.files_read, partial.db), (1, Some(214)));
        assert!(analyze_dir(&dir).is_err());
    }

    #[test]
    fn serialization_and_json_grammar() {
        let r = parse(Log::Consumer, "started audio aplay -r 48000\nunderrun!!! (at least 12.25 ms long)");
        let json = r.to_json();
        assert!(valid_json(&json));
        assert!(json.contains("\"playback_max_ms\":12.25"));
        assert!(json.contains("\"video_frames\":null"));
        assert!(json.contains("\"fallback_plain_48k\":false"));
        assert!(valid_json(&Report::default().to_json()));
        assert!(valid_json(r#"{"a":[true,null,-3.5e+2,"\u4e00\""]}"#));
        for invalid in ["{", "[0,]", "01", "NaN", "{\"x\":1} garbage", "\"\n\""] {
            assert!(!valid_json(invalid));
        }
    }
}
