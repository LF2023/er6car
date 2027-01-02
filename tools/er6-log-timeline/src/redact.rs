//! Lossy, deny-by-default redaction. No substring of input becomes event text.
pub type Tags = Vec<&'static str>;

#[derive(Default)]
pub struct Filter {
    pem: bool,
    status_pending: bool,
    last_seq: Option<u32>,
}

fn word(c: char) -> bool { c.is_alphanumeric() || c == '_' }
fn has(s: &str, pattern: &str) -> bool {
    s.match_indices(pattern).any(|(i, _)| !s[..i].ends_with(word) && !s[i + pattern.len()..].starts_with(word))
}

impl Filter {
    pub fn extract(&mut self, line: &str) -> Tags {
        let mut tags = Vec::new();
        let lower = line.to_ascii_lowercase();
        if lower.contains("-----begin") && lower.contains("private key") { self.pem = true }
        if self.pem {
            if lower.contains("-----end") && lower.contains("private key") { self.pem = false }
            return tags
        }
        let s = lower.split_whitespace().collect::<Vec<_>>().join(" ")
            .replace(": ", ":").replace(" =", "=").replace("= ", "=").replace(['"', '\''], "");
        for key in ["wired_tcp_accept", "ccmp", "kind=0", "ch=6", "biz=19", "biz=20", "oper_type=1",
            "auth", "hichain", "hisight", "video_error", "video_prerolled", "video_playing",
            "pipeline_blocked_restart", "mic1", "cryptoswitch", "audioparameter", "mic_streaming",
            "microphone_ready", "xrun", "underrun", "hwnearby", "cdc_ncm", "wwan0", "carrier=1",
            "operstate=up", "link_down", "disconnect", "reconnect", "timeout", "usb0", "cseq"] {
            if has(&s, key) { tags.push(key) }
        }
        for (pattern, key) in [
            ("stage video=playing", "video_playing"),
            ("stage video=prerolled", "video_prerolled"),
            ("stage video=error", "video_error"),
            ("stage mic=streaming", "mic_streaming"),
            ("stage mic=ready", "microphone_ready"),
            ("stage mic=stopped", "mic_stopped"),
            ("transport_selected:usb_ncm", "transport_selected: usb_ncm"), ("usb_connection:true", "usb_connection: true"),
            ("msdp_trigger_method:options", "msdp_trigger_method: OPTIONS"), ("carrier=0", "link_down"),
            ("operstate=down", "link_down"), ("disconnected", "disconnect"), ("reconnected", "reconnect"),
            ("handshake_start", "handshake_start"), ("handshake_complete", "handshake_complete"),
            ("auth_success", "auth_success"), ("auth_ok", "auth_success"), ("auth_failed", "auth_failed"),
            ("mic_streaming:false", "mic_stopped"), ("mic_streaming=0", "mic_stopped"), ("mic_streaming:off", "mic_stopped")
        ] {
            if (has(&s, pattern) || (pattern.contains(':') && has(&s, &pattern.replace(':', "=")))) && !tags.contains(&key) { tags.push(key) }
        }
        if tags.contains(&"mic_stopped") {
            tags.retain(|&tag| tag != "mic_streaming");
        }
        if tags.contains(&"auth") || tags.contains(&"hichain") {
            if ["failed", "failure", "error", "denied", "fail"].iter().any(|p| has(&s, p)) {
                tags.push("auth_failed")
            } else if ["success", "succeeded", "ok", "complete", "completed", "done", "authenticated"].iter().any(|p| has(&s, p)) {
                tags.push("auth_success")
            }
        }
        if tags.contains(&"usb0") {
            if s.contains("block") { tags.push("usb0_blocked") }
            if s.contains("ignor") { tags.push("usb0_ignored") }
        }
        self.rtsp(&s, &mut tags);
        tags
    }

    fn rtsp(&mut self, s: &str, tags: &mut Tags) {
        let count = s.matches("rtsp/1.0 200 ok").count();
        let mut duplicate = count > 1 || (count > 0 && self.status_pending);
        if count > 0 {
            tags.push("RTSP/1.0 200 OK");
            self.status_pending = true;
        } else if s.contains("rtsp/1.0") || tags.contains(&"disconnect") { self.status_pending = false; self.last_seq = None }
        if self.status_pending {
            if let Some((_, v)) = s.split_once("cseq") {
                let seq = v.trim_start_matches([':', '=', ' ']).split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<u32>().ok());
                duplicate |= seq.is_some() && seq == self.last_seq;
                self.last_seq = seq;
                self.status_pending = false;
            }
        }
        if duplicate { tags.push("duplicate_rtsp_status") }
    }
}
