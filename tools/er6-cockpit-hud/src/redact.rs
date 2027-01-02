//! Only reconstruct known telemetry. Arbitrary log text, including unlabeled
//! identifiers and quoted secrets spanning multiple fields, is never copied.
#[derive(Default, Debug)]
pub struct Event {
    pub transport: Option<&'static str>,
    pub wired: Option<bool>,
    pub media: Option<bool>,
    pub stats: bool,
    pub fps: Option<u32>,
    pub kbps: Option<u32>,
    pub mic: Option<&'static str>,
}

fn tokens(line: &str) -> impl Iterator<Item = &str> + Clone {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .filter(|word| !word.is_empty())
}

fn sensitive(word: &str) -> bool {
    ["pass", "psk", "key", "secret", "serial", "pin", "ssid", "vin", "pwd", "token"]
        .iter()
        .any(|part| word.contains(*part))
}

fn flag(value: Option<&str>) -> bool {
    !matches!(value, Some("false" | "no" | "0" | "off" | "closed" | "down" | "inactive"))
}

// Accept short decimal counters only. Never truncate a longer identifier
// to a valid number. Keep the integral part of fractional readings.
fn counter(value: &str) -> Option<u32> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if whole.len() > 5 || fraction.len() > 3
        || !value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || fraction.contains('.')
    {
        return None;
    }
    whole.parse().ok()
}

impl Event {
    pub fn parse(line: &str) -> Self {
        let lower = line.to_ascii_lowercase();
        let mut words = tokens(&lower).peekable();
        let mut event = Self::default();
        while let Some(word) = words.next() {
            if sensitive(word) {
                break;
            }
            let next = words.peek().copied();
            match word {
                "transport_selected" => {
                    for value in words.clone().take(4) {
                        if sensitive(value) {
                            break;
                        }
                        match value {
                            "wifi" => { event.transport = Some("wifi"); break; }
                            "usb_ncm" => { event.transport = Some("usb_ncm"); break; }
                            _ => {}
                        }
                    }
                }
                "wired_tcp_accept" => event.wired = Some(flag(next)),
                "media_live" => event.media = Some(flag(next)),
                "bridge_stats" => event.stats = true,
                "fps" if event.stats => event.fps = next.and_then(counter),
                "kbps" if event.stats => event.kbps = next.and_then(counter),
                "mic_phase" => {
                    let phase = if matches!(next, Some("phase" | "state" | "to")) {
                        words.clone().nth(1)
                    } else { next };
                    event.mic = match phase {
                        Some("ready") => Some("Ready"),
                        Some("idle") => Some("Idle"),
                        Some("starting") => Some("Starting"),
                        Some("active") => Some("Active"),
                        Some("streaming") => Some("Streaming"),
                        Some("recording") => Some("Recording"),
                        Some("stopped") => Some("Stopped"),
                        Some("error") => Some("Error"),
                        Some("disabled") => Some("Disabled"),
                        Some("muted") => Some("Muted"),
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        event
    }

    pub fn sanitized(&self) -> String {
        let mut parts = Vec::new();
        if let Some(t) = self.transport { parts.push(format!("transport_selected={t}")); }
        if let Some(v) = self.wired { parts.push(format!("wired_tcp_accept={v}")); }
        if let Some(v) = self.media { parts.push(format!("media_live={v}")); }
        if self.stats { parts.push("bridge_stats".into()); }
        if let Some(v) = self.fps { parts.push(format!("fps={v}")); }
        if let Some(v) = self.kbps { parts.push(format!("kbps={v}")); }
        if let Some(v) = self.mic { parts.push(format!("mic_phase={v}")); }
        if parts.is_empty() { "[redacted]".into() } else { parts.join(" ") }
    }
}

pub fn sanitize(line: &str) -> String {
    Event::parse(line).sanitized()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Generate adversarial inputs in memory only. No identifiers in fixture files.
    fn check(extra: String) {
        assert_eq!(sanitize(&format!("media_live {extra}")), "media_live=true");
    }

    #[test]
    fn colon_mac() { check(["ab"; 6].join(":")); }
    #[test]
    fn device_mac() { check(format!("dev_{}", ["Cd"; 6].join("_"))); }
    #[test]
    fn ethernet_mac() { check(format!("enx{}", "fe".repeat(6))); }
    #[test]
    fn bssid() { check(format!("BSSID={}", ["ef"; 6].join("-"))); }
    #[test]
    fn pin() { check("7".repeat(6)); }
    #[test]
    fn vin() { check("A".repeat(17)); }
    #[test]
    fn passphrase() { check(format!("pass{}=\"{} bridge_stats fps=22\"", "phrase", "x".repeat(9))); }
    #[test]
    fn wifi_key() { check(format!("WiFi_{} = {}", "Key", "z".repeat(12))); }
    #[test]
    fn serial() { check(format!("Serial{}: {}", "Number", "S".repeat(11))); }
    #[test]
    fn unlabeled() { assert_eq!(sanitize("unknown text"), "[redacted]"); }
    #[test]
    fn pin_as_metric() {
        assert_eq!(sanitize(&format!("bridge_stats kbps={}", "8".repeat(6))), "bridge_stats");
    }
    #[test]
    fn fractional_fps() {
        assert_eq!(sanitize("bridge_stats fps=29.97 kbps=800"), "bridge_stats fps=29 kbps=800");
    }
    #[test]
    fn unknown_transport() { assert_eq!(sanitize("transport_selected other"), "[redacted]"); }
    #[test]
    fn nested_transport() {
        assert_eq!(sanitize("transport_selected mode=wifi"), "transport_selected=wifi");
    }
    #[test]
    fn uppercase_phase() { assert_eq!(sanitize("MIC_PHASE=READY"), "mic_phase=Ready"); }
    #[test]
    fn unknown_phase() { assert_eq!(sanitize("mic_phase custom"), "[redacted]"); }
    #[test]
    fn phase_transition() { assert_eq!(sanitize("mic_phase to=Active"), "mic_phase=Active"); }
    #[test]
    fn quoted_key_boundary() {
        assert_eq!(sanitize("key: \"media_live\""), "[redacted]");
    }
    #[test]
    fn mixed_case_serial() { assert_eq!(sanitize(&format!("sErIaL{}=media_live", "nUmBeR")), "[redacted]"); }
    #[test]
    fn malformed_counter() { assert_eq!(counter("1.2.3"), None); }
    #[test]
    fn negative_counter() { assert_eq!(counter("-1"), None); }
    #[test]
    fn standalone_metric() { assert_eq!(sanitize("fps=60"), "[redacted]"); }
    #[test]
    fn disabled_media() { assert_eq!(sanitize("media_live=off"), "media_live=false"); }
    #[test]
    fn closed_socket() { assert_eq!(sanitize("wired_tcp_accept closed"), "wired_tcp_accept=false"); }
    #[test]
    fn unicode_noise() { assert_eq!(sanitize("设备信息 · media_live"), "media_live=true"); }
}
