//! HiCar media protocol (HelloCar `media.sock`) + ER6 input mapping.
//!
//! Record layout (docs/media-protocol.md of HelloCar):
//!   u32 LE `N` | kind u8 | flags u8 | reserved u16 | pts_us u64 LE | payload (N-12 bytes)
//!
//! Receiver -> consumer kinds: 1 Config(w,h,fps), 2 H.264 Annex B (flags bit0 = IDR),
//! 3 PCM s16le 48000 stereo (flags 0 media, 3 modem/call), 4 Source (flags bit0 active),
//! 5 Audio on/off (payload[0] 0/1), 6 Video fence, 7 Mic ctl JSON, 8 return_to_car.
//!
//! Consumer -> receiver: kind 129, flags/reserved/pts = 0, UTF-8 JSON payload:
//!   {"type":"touch","contacts":[{"x":0.9,"y":0.5,"down":true}]}
//!   {"type":"touch","contacts":[]}
//!   {"type":"key-press","code":N}   (0 home,1 back,2 confirm,3 left,4 right,5 up,6 down,7 play/pause,8 next,9 previous,10 call,11 voice)
//!   {"type":"keyframe"} / {"type":"return-projection"}

pub const KIND_CONFIG: u8 = 1;
pub const KIND_VIDEO: u8 = 2;
pub const KIND_AUDIO: u8 = 3;
pub const KIND_SOURCE: u8 = 4;
pub const KIND_AUDIO_CTL: u8 = 5;
pub const KIND_VIDEO_FENCE: u8 = 6;
pub const KIND_MIC_CTL: u8 = 7;
pub const KIND_RETURN_TO_CAR: u8 = 8;
pub const KIND_FEEDBACK: u8 = 129;

pub const MAX_RECORD: usize = 512 * 1024 + 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Config { width: u32, height: u32, fps: u32 },
    Video { idr: bool, data: Vec<u8> },
    Audio { flags: u8, data: Vec<u8> },
    Source { active: bool },
    AudioCtl { on: bool, flags: u8 },
    VideoFence,
    MicCtl(Vec<u8>),
    ReturnToCar,
    Other { kind: u8, flags: u8, data: Vec<u8> },
}

/// Drain as many complete records as available from `buf`.
pub fn drain_records(buf: &mut Vec<u8>) -> Result<Vec<Record>, String> {
    let mut out = Vec::new();
    loop {
        if buf.len() < 4 {
            break;
        }
        let n = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        if n < 12 || n > MAX_RECORD {
            return Err(format!("invalid record length {n}"));
        }
        if buf.len() < 4 + n {
            break;
        }
        let rec = &buf[4..4 + n];
        let kind = rec[0];
        let flags = rec[1];
        let data = rec[12..].to_vec();
        let r = match kind {
            KIND_CONFIG if data.len() >= 12 => Record::Config {
                width: u32::from_le_bytes([data[0], data[1], data[2], data[3]]),
                height: u32::from_le_bytes([data[4], data[5], data[6], data[7]]),
                fps: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
            },
            KIND_VIDEO => Record::Video { idr: flags & 1 != 0, data },
            KIND_AUDIO => Record::Audio { flags, data },
            KIND_SOURCE => Record::Source { active: flags & 1 != 0 },
            KIND_AUDIO_CTL if !data.is_empty() => Record::AudioCtl { on: data[0] != 0, flags },
            KIND_VIDEO_FENCE => Record::VideoFence,
            KIND_MIC_CTL => Record::MicCtl(data),
            KIND_RETURN_TO_CAR => Record::ReturnToCar,
            _ => Record::Other { kind, flags, data },
        };
        out.push(r);
        buf.drain(..4 + n);
    }
    Ok(out)
}

/// Encode a kind=129 feedback record (flags/reserved/pts zero).
pub fn feedback_record(json: &str) -> Vec<u8> {
    let n = 12 + json.len();
    let mut out = Vec::with_capacity(4 + n);
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.push(KIND_FEEDBACK);
    out.push(0);
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(&[0u8; 8]);
    out.extend_from_slice(json.as_bytes());
    out
}

pub fn touch_feedback(x: f64, y: f64, down: bool) -> Vec<u8> {
    let x = x.clamp(0.0, 1.0);
    let y = y.clamp(0.0, 1.0);
    if down {
        feedback_record(&format!(
            "{{\"type\":\"touch\",\"contacts\":[{{\"x\":{x:.4},\"y\":{y:.4},\"down\":true}}]}}"
        ))
    } else {
        feedback_record("{\"type\":\"touch\",\"contacts\":[]}")
    }
}

pub fn key_feedback(code: u8) -> Vec<u8> {
    feedback_record(&format!("{{\"type\":\"key-press\",\"code\":{code}}}"))
}

pub fn keyframe_feedback() -> Vec<u8> {
    feedback_record("{\"type\":\"keyframe\"}")
}

/// Consumer -> receiver "return to projection" request. The receiver side handles
/// this message (live.rs bumps `return_projection`, which makes the owner send
/// `dmsdp-display-resume` and recover the video link), but the consumer has no
/// trigger for it yet: nothing in the ER6 input mapping asks to leave the native
/// car UI. Kept so the protocol stays complete and the gap is explicit.
pub fn return_projection_feedback() -> Vec<u8> {
    feedback_record("{\"type\":\"return-projection\"}")
}

/// Consumer -> receiver display pipeline status (P0-3). Stages: "prerolled",
/// "playing", "error", "stopped", "exit". HelloCar exposes the last value as
/// `consumer_display` in its status so the owner can emit a staged event.
pub fn display_feedback(stage: &str) -> Vec<u8> {
    let stage = match stage {
        "prerolled" | "playing" | "error" | "stopped" | "exit" => stage,
        _ => "error",
    };
    feedback_record(&format!("{{\"type\":\"display-status\",\"stage\":\"{stage}\"}}"))
}

/// Display pipeline stage derived from GStreamer's own bus messages
/// (`gst-launch-1.0 -m`, without `-q`, prints them to stdout).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GstStage {
    /// Pipeline reached PAUSED after preroll: a decoded buffer reached the sink.
    Prerolled,
    /// Pipeline state-changed to PLAYING.
    Playing,
    /// Error message on the bus (or gst-launch fatal error line).
    Error,
    /// End of stream.
    Eos,
}

/// Classify one line of `gst-launch-1.0 -m` output. The structured bus lines look
/// like `Got message #12 from element "pipeline0" (state-changed): GstMessageState,
/// old-state=..., new-state=(GstState)PLAYING, ...`; the progress line
/// `Pipeline is PREROLLED ...` is printed by gst-launch when the pipeline
/// actually prerolled. Prints from a fake program are NOT accepted as proof by
/// the test-suite; real GStreamer output is used there.
pub fn classify_gst_line(line: &str) -> Option<GstStage> {
    if line.contains("from element \"pipeline0\" (state-changed)") {
        // GStreamer prints state nick names in lower case: (GstState)paused / (GstState)playing.
        let lower = line.to_ascii_lowercase();
        if lower.contains("new-state=(gststate)playing") {
            return Some(GstStage::Playing);
        }
        if lower.contains("new-state=(gststate)paused") {
            return Some(GstStage::Prerolled);
        }
        return None;
    }
    if line.contains("from element \"pipeline0\" (error)")
        || line.starts_with("ERROR:")
        || line.contains("ERROR: from element")
    {
        return Some(GstStage::Error);
    }
    if line.contains("from element \"pipeline0\" (eos)") || line.contains("Got EOS from element") {
        return Some(GstStage::Eos);
    }
    if line.contains("Pipeline is PREROLLED") {
        return Some(GstStage::Prerolled);
    }
    None
}

/// Evdev (armv7 32-bit `input_event`, 16 bytes): type u16 @8, code u16 @10, value i32 @12.
pub fn decode_event(buf: &[u8; 16]) -> (u16, u16, i32) {
    (
        u16::from_le_bytes([buf[8], buf[9]]),
        u16::from_le_bytes([buf[10], buf[11]]),
        i32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]),
    )
}

/// Touch area in raw evdev coordinates (ER6 touch: ABS_MT_POSITION_X/Y, typical 0..959 / 0..1279).
#[derive(Debug, Clone, Copy)]
pub struct TouchArea {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

impl Default for TouchArea {
    fn default() -> Self {
        TouchArea { min_x: 0, max_x: 959, min_y: 0, max_y: 1279 }
    }
}

impl TouchArea {
    pub fn parse(s: &str) -> Result<Self, String> {
        let v: Vec<i32> = s
            .split(',')
            .map(|p| p.trim().parse::<i32>().map_err(|_| "invalid touch area".to_string()))
            .collect::<Result<_, _>>()?;
        if v.len() != 4 || v[2] <= v[0] || v[3] <= v[1] {
            return Err("touch area must be minX,minY,maxX,maxY with min<max".into());
        }
        Ok(TouchArea { min_x: v[0], min_y: v[1], max_x: v[2], max_y: v[3] })
    }
    pub fn normalize(&self, x: i32, y: i32) -> (f64, f64) {
        let w = (self.max_x - self.min_x) as f64;
        let h = (self.max_y - self.min_y) as f64;
        let nx = ((x - self.min_x) as f64 / w).clamp(0.0, 1.0);
        let ny = ((y - self.min_y) as f64 / h).clamp(0.0, 1.0);
        (nx, ny)
    }
}

pub fn multi_touch_feedback(area: TouchArea, contacts: &[(u8, i32, i32)]) -> Vec<u8> {
    let points = contacts.iter().take(5).map(|&(id, x, y)| {
        let (x, y) = area.normalize(x, y);
        format!(r#"{{"id":{id},"x":{x:.4},"y":{y:.4},"down":true}}"#)
    }).collect::<Vec<_>>().join(",");
    feedback_record(&format!(r#"{{"type":"touch","contacts":[{points}]}}"#))
}

/// Type B contact snapshots. Slot numbers remain stable across a partial lift.
#[derive(Default)]
pub struct MultiTouchState {
    slot: usize,
    slots: [(bool, i32, i32); 5],
    last: Vec<(u8, i32, i32)>,
    uses_tracking: bool,
    sync_lost: bool,
}

impl MultiTouchState {
    pub fn new() -> Self { Self::default() }

    pub fn feed(&mut self, kind: u16, code: u16, value: i32) -> Option<Vec<(u8, i32, i32)>> {
        if self.sync_lost {
            if (kind, code) == (0, 0) { self.sync_lost = false; }
            return None;
        }
        match (kind, code) {
            (0, 3) => {
                let release = !self.last.is_empty() || self.slots.iter().any(|s| s.0);
                *self = Self { sync_lost: true, uses_tracking: self.uses_tracking, ..Self::default() };
                return release.then(Vec::new);
            }
            (3, 47) => self.slot = value as usize,
            (3, 57) => {
                if !self.uses_tracking { self.slots[0].0 = false; }
                self.uses_tracking = true;
                if let Some(s) = self.slots.get_mut(self.slot) { s.0 = value >= 0; }
            }
            (3, 53) => if let Some(s) = self.slots.get_mut(self.slot) { s.1 = value; },
            (3, 54) => if let Some(s) = self.slots.get_mut(self.slot) { s.2 = value; },
            (3, 0) if !self.uses_tracking => self.slots[0].1 = value,
            (3, 1) if !self.uses_tracking => self.slots[0].2 = value,
            (1, 330) if !self.uses_tracking => self.slots[0].0 = value != 0,
            (0, 0) => {
                let points: Vec<_> = self.slots.iter().enumerate()
                    .filter_map(|(i, &(active, x, y))| active.then_some((i as u8, x, y))).collect();
                if points != self.last {
                    self.last.clone_from(&points);
                    return Some(points);
                }
            }
            _ => {}
        }
        None
    }
}

/// Touch state machine (port of the ER6 host_er6.js event5 logic for slot 0).
#[derive(Debug)]
pub struct TouchState {
    slot: i32,
    x: i32,
    y: i32,
    touching: bool,
    uses_tracking: bool,
    sync_lost: bool,
}

impl Default for TouchState {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchState {
    pub fn new() -> Self {
        TouchState { slot: 0, x: 0, y: 0, touching: false, uses_tracking: false, sync_lost: false }
    }

    /// Feed one event; returns `Some((x, y, down))` on SYN_REPORT (or a forced release).
    pub fn feed(&mut self, kind: u16, code: u16, value: i32) -> Option<(i32, i32, bool)> {
        if self.sync_lost {
            if kind == 0 && code == 0 {
                self.sync_lost = false;
            }
            return None;
        }
        match (kind, code) {
            (0, 3) => {
                // SYN_DROPPED
                self.sync_lost = true;
                if self.touching {
                    self.touching = false;
                    return Some((self.x, self.y, false));
                }
                None
            }
            (3, 47) => {
                self.slot = value;
                None
            }
            (3, 53) if self.slot == 0 => {
                self.x = value;
                None
            }
            (3, 54) if self.slot == 0 => {
                self.y = value;
                None
            }
            (3, 57) if self.slot == 0 => {
                self.uses_tracking = true;
                self.touching = value >= 0;
                None
            }
            (1, 330) if !self.uses_tracking => {
                self.touching = value != 0;
                None
            }
            (0, 0) => Some((self.x, self.y, self.touching)),
            _ => None,
        }
    }
}

/// Linux evdev event types and key range used by physical key routing.
pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;
pub const KEY_MAX: u16 = 0x2ff;
pub const KEY_UNKNOWN: u16 = 240;
pub const KEY_VOLUMEDOWN: u16 = 114;
pub const KEY_VOLUMEUP: u16 = 115;
pub const KEY_MUTE: u16 = 113;

/// Historical fixed ER6 key codes (docs/media-protocol.md).
///  402 prev -> 9 previous; 403 next -> 8 next; 164 play/pause -> 7;
///  139 MENU -> 0 home; 169 phone -> 10 call (answer/hang up).
///  Optional SRC and voice mappings can add device-specific aliases.
pub fn map_key(code: u16) -> Option<u8> {
    match code {
        402 => Some(9),
        403 => Some(8),
        164 => Some(7),
        139 => Some(0),
        169 => Some(10),
        158 | 1 => Some(1),
        172 => Some(0),
        28 | 96 => Some(2),
        103 => Some(5),
        108 => Some(6),
        105 => Some(3),
        106 => Some(4),
        200 | 207 => Some(13),
        201 | 119 | 166 => Some(14),
        582 => Some(11),
        _ => None,
    }
}

/// Fixed mappings take priority over validated optional SRC/voice mappings.
pub fn map_key_with_optional(code: u16, src: Option<u16>, voice: Option<u16>) -> Option<u8> {
    map_key(code)
        .or_else(|| (src == Some(code)).then_some(1))
        .or_else(|| (voice == Some(code)).then_some(11))
}

/// Routing decision for one decoded evdev event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEventAction {
    /// Mapped key press (`value == 1`): send this HiCar key-press code.
    Feedback(u8),
    /// Mapped key release/autorepeat: consume without feedback or passthrough.
    Ignore,
    /// Unmapped key or SYN: pass through to factory while grabbed.
    Passthrough,
}

/// Decide how a physical key event is handled. Mapped keys never pass through
/// while grabbed (so factory key handlers do not double-handle them); every
/// unmapped key (including volume/mute and unconfigured SRC/voice keys) stays
/// available to the factory via uinput passthrough.
pub fn key_event_action(
    kind: u16,
    code: u16,
    value: i32,
    src: Option<u16>,
    voice: Option<u16>,
) -> KeyEventAction {
    if kind == EV_SYN {
        return KeyEventAction::Passthrough;
    }
    if kind != EV_KEY {
        return KeyEventAction::Ignore;
    }
    match map_key_with_optional(code, src, voice) {
        Some(fb_code) if value == 1 => KeyEventAction::Feedback(fb_code),
        Some(_) => KeyEventAction::Ignore,
        None => KeyEventAction::Passthrough,
    }
}

/// Validate optional SRC and voice key code candidates as one configuration.
/// Empty/absent disables optional mappings. Valid values are returned for
/// runtime mapping; any invalid, conflicting or duplicate candidate rejects the
/// whole optional configuration (fixed mappings still work). Linux KEY_MAX is
/// 0x2ff; KEY_RESERVED and KEY_UNKNOWN are not valid configured controls.
/// Fixed keys and factory volume/mute keys are reserved, never overridden.
pub fn validate_optional_media_keys(
    src: Option<&str>,
    voice: Option<&str>,
) -> Result<(Option<u16>, Option<u16>), &'static str> {
    fn parse(value: Option<&str>) -> Result<Option<u16>, ()> {
        let t = value.unwrap_or("").trim();
        if t.is_empty() {
            return Ok(None);
        }
        let n = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            if h.is_empty() || !h.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(()); }
            u16::from_str_radix(h, 16).map_err(|_| ())?
        } else {
            if !t.bytes().all(|b| b.is_ascii_digit()) { return Err(()); }
            t.parse::<u16>().map_err(|_| ())?
        };
        if !(1..=KEY_MAX).contains(&n) || n == KEY_UNKNOWN {
            return Err(());
        }
        Ok(Some(n))
    }

    let src = parse(src).map_err(|_| "invalid HELLOCAR_KEY_SRC")?;
    let voice = parse(voice).map_err(|_| "invalid HELLOCAR_KEY_VOICE")?;
    // Never override historical fixed mappings (including phone) or factory
    // volume/mute. Neither a duplicate nor an invalid optional setting wins.
    let conflicts = |n| map_key(n).is_some() || [KEY_MUTE, KEY_VOLUMEDOWN, KEY_VOLUMEUP].contains(&n);
    if src.is_some_and(conflicts) {
        return Err("HELLOCAR_KEY_SRC conflicts with fixed/factory mapping");
    }
    if voice.is_some_and(conflicts) {
        return Err("HELLOCAR_KEY_VOICE conflicts with fixed/factory mapping");
    }
    if src.is_some() && src == voice {
        return Err("HELLOCAR_KEY_SRC and HELLOCAR_KEY_VOICE duplicate");
    }
    Ok((src, voice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extended_keys_preserve_volume_passthrough() {
        for (code, key) in [(158,1),(1,1),(172,0),(28,2),(96,2),(103,5),(108,6),(105,3),(106,4),
                            (200,13),(207,13),(201,14),(119,14),(166,14),(582,11)] {
            assert_eq!(map_key(code), Some(key));
        }
        for code in [113, 114, 115] { assert_eq!(map_key(code), None); }
    }

    #[test]
    fn pinch_move_and_partial_lift() {
        let mut t = MultiTouchState::new();
        for slot in [1, 0] {
            t.feed(3, 47, slot);
            t.feed(3, 57, slot + 10);
            t.feed(3, 53, 100 + slot);
            t.feed(3, 54, 50);
        }
        assert_eq!(t.feed(0, 0, 0), Some(vec![(0,100,50),(1,101,50)]));
        assert_eq!(t.feed(0, 0, 0), None);
        t.feed(3, 53, 20);
        assert_eq!(t.feed(0, 0, 0), Some(vec![(0,20,50),(1,101,50)]));
        t.feed(3, 57, -1);
        assert_eq!(t.feed(0, 0, 0), Some(vec![(1,101,50)]));
        t.feed(3, 47, 1);
        t.feed(3, 57, -1);
        assert_eq!(t.feed(0, 0, 0), Some(vec![]));
    }

    #[test]
    fn dropped_sync_releases_and_ignores_stale_events() {
        let mut t = MultiTouchState::new();
        t.feed(1, 330, 1);
        t.feed(3, 53, 50);
        assert_eq!(t.feed(0, 0, 0), Some(vec![(0,50,0)]));
        assert_eq!(t.feed(0, 3, 0), Some(vec![]));
        t.feed(3, 57, 1);
        assert_eq!(t.feed(0, 0, 0), None);
        assert_eq!(t.feed(0, 0, 0), None);
    }

    #[test]
    fn multi_touch_feedback_layout() {
        let a = TouchArea::default();
        assert_eq!(&multi_touch_feedback(a, &[(2,959,0)])[16..],
                   br#"{"type":"touch","contacts":[{"id":2,"x":1.0000,"y":0.0000,"down":true}]}"#);
        assert_eq!(multi_touch_feedback(a, &[]), touch_feedback(0.0, 0.0, false));
    }

    #[test]
    fn optional_media_keys_empty_stays_disabled_and_valid_candidates_map() {
        assert_eq!(validate_optional_media_keys(None, None), Ok((None, None)));
        assert_eq!(validate_optional_media_keys(Some("  "), Some("")), Ok((None, None)));
        // Synthetic numeric values only, not claims about vehicle keycodes.
        assert_eq!(validate_optional_media_keys(Some("300"), Some("0x12d")), Ok((Some(300), Some(301))));
        assert_eq!(validate_optional_media_keys(None, Some("0X12D")), Ok((None, Some(301))));
        assert_eq!(map_key(169), Some(10));
        assert_eq!(map_key_with_optional(300, Some(300), Some(301)), Some(1));
        assert_eq!(map_key_with_optional(301, Some(300), Some(301)), Some(11));
        assert_eq!(map_key_with_optional(300, Some(301), None), None);
        // Fixed mappings keep priority even if a caller bypasses validation.
        assert_eq!(map_key_with_optional(139, Some(139), None), Some(0));
        assert_eq!(map_key_with_optional(169, None, Some(169)), Some(10));
        assert_eq!(map_key_with_optional(402, Some(300), None), Some(9));
    }

    #[test]
    fn key_event_action_consumes_mapped_keys_and_passes_unmapped_through() {
        // Fixed mapped keys: only press generates feedback; release/autorepeat are consumed.
        assert_eq!(key_event_action(EV_KEY, 403, 1, None, None), KeyEventAction::Feedback(8));
        assert_eq!(key_event_action(EV_KEY, 403, 0, None, None), KeyEventAction::Ignore);
        assert_eq!(key_event_action(EV_KEY, 403, 2, None, None), KeyEventAction::Ignore);
        assert_eq!(key_event_action(EV_KEY, 169, 1, None, None), KeyEventAction::Feedback(10));
        // Optional validated SRC/voice keys generate feedback on press.
        assert_eq!(key_event_action(EV_KEY, 300, 1, Some(300), Some(301)), KeyEventAction::Feedback(1));
        assert_eq!(key_event_action(EV_KEY, 301, 1, Some(300), Some(301)), KeyEventAction::Feedback(11));
        // Unmapped keys and SYN are passed through so the factory never loses keys.
        assert_eq!(key_event_action(EV_KEY, 300, 1, None, None), KeyEventAction::Passthrough);
        assert_eq!(key_event_action(EV_KEY, 300, 0, None, None), KeyEventAction::Passthrough);
        for code in [KEY_MUTE, KEY_VOLUMEDOWN, KEY_VOLUMEUP] {
            assert_eq!(key_event_action(EV_KEY, code, 1, None, None), KeyEventAction::Passthrough);
            assert_eq!(key_event_action(EV_KEY, code, 0, None, None), KeyEventAction::Passthrough);
        }
        assert_eq!(key_event_action(EV_SYN, 0, 0, None, None), KeyEventAction::Passthrough);
        assert_eq!(key_event_action(3, 53, 1, None, None), KeyEventAction::Ignore);
    }

    #[test]
    fn optional_media_keys_reject_invalid_conflicting_and_duplicate_values() {
        for bad in ["0", "240", "768", "65536", "0x300", "0x", "-1", "+300", "300.0", "0xZZ"] {
            assert_eq!(validate_optional_media_keys(Some(bad), None), Err("invalid HELLOCAR_KEY_SRC"));
            assert_eq!(validate_optional_media_keys(None, Some(bad)), Err("invalid HELLOCAR_KEY_VOICE"));
        }
        for code in [113, 114, 115, 139, 164, 169, 402, 403] {
            let value = code.to_string();
            assert!(validate_optional_media_keys(Some(&value), None).is_err());
            assert!(validate_optional_media_keys(None, Some(&value)).is_err());
        }
        assert_eq!(validate_optional_media_keys(Some("300"), Some("0x12c")),
            Err("HELLOCAR_KEY_SRC and HELLOCAR_KEY_VOICE duplicate"));
        assert!(validate_optional_media_keys(Some("300"), Some("bad")).is_err());
        assert!(validate_optional_media_keys(Some("bad"), Some("300")).is_err());
    }

    fn rec(kind: u8, flags: u8, payload: &[u8]) -> Vec<u8> {
        let n = 12 + payload.len();
        let mut v = Vec::new();
        v.extend_from_slice(&(n as u32).to_le_bytes());
        v.push(kind);
        v.push(flags);
        v.extend_from_slice(&[0, 0]);
        v.extend_from_slice(&[0u8; 8]);
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn parse_config_video_audio_and_partial() {
        let mut buf = Vec::new();
        let mut cfg = Vec::new();
        cfg.extend_from_slice(&800u32.to_le_bytes());
        cfg.extend_from_slice(&480u32.to_le_bytes());
        cfg.extend_from_slice(&30u32.to_le_bytes());
        buf.extend(rec(KIND_CONFIG, 0, &cfg));
        buf.extend(rec(KIND_VIDEO, 1, b"\x00\x00\x00\x01h264"));
        buf.extend(rec(KIND_AUDIO, 3, &[1, 2, 3, 4]));
        let partial = rec(KIND_VIDEO_FENCE, 0, &[]);
        buf.extend(&partial[..5]); // incomplete tail
        let rs = drain_records(&mut buf).unwrap();
        assert_eq!(rs.len(), 3);
        assert_eq!(rs[0], Record::Config { width: 800, height: 480, fps: 30 });
        assert_eq!(rs[1], Record::Video { idr: true, data: b"\x00\x00\x00\x01h264".to_vec() });
        assert_eq!(rs[2], Record::Audio { flags: 3, data: vec![1, 2, 3, 4] });
        assert_eq!(buf.len(), 5);
        buf.extend(&partial[5..]);
        let rs = drain_records(&mut buf).unwrap();
        assert_eq!(rs, vec![Record::VideoFence]);
        assert!(buf.is_empty());
    }

    #[test]
    fn control_records() {
        let mut buf = Vec::new();
        buf.extend(rec(KIND_SOURCE, 1, &[]));
        buf.extend(rec(KIND_SOURCE, 0, &[]));
        buf.extend(rec(KIND_AUDIO_CTL, 0, &[1]));
        buf.extend(rec(KIND_AUDIO_CTL, 3, &[0]));
        buf.extend(rec(KIND_RETURN_TO_CAR, 0, &[]));
        buf.extend(rec(KIND_MIC_CTL, 0, br#"{"generation":1,"active":true}"#));
        let rs = drain_records(&mut buf).unwrap();
        assert_eq!(rs[0], Record::Source { active: true });
        assert_eq!(rs[1], Record::Source { active: false });
        assert_eq!(rs[2], Record::AudioCtl { on: true, flags: 0 });
        assert_eq!(rs[3], Record::AudioCtl { on: false, flags: 3 });
        assert_eq!(rs[4], Record::ReturnToCar);
        assert!(matches!(rs[5], Record::MicCtl(_)));
    }

    #[test]
    fn invalid_length_rejected() {
        let mut buf = 5u32.to_le_bytes().to_vec();
        buf.extend_from_slice(&[0; 10]);
        assert!(drain_records(&mut buf).is_err());
    }

    #[test]
    fn feedback_record_layout() {
        let r = key_feedback(8);
        let n = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
        assert_eq!(n, r.len() - 4);
        assert_eq!(r[4], KIND_FEEDBACK);
        assert_eq!(&r[5..16], &[0u8; 11]); // flags, reserved, pts zero
        assert_eq!(&r[16..], b"{\"type\":\"key-press\",\"code\":8}");
        let t = touch_feedback(1.5, -0.2, true);
        let s = String::from_utf8(t[16..].to_vec()).unwrap();
        assert!(s.contains("\"x\":1.0000") && s.contains("\"y\":0.0000") && s.contains("down\":true"));
        let up = touch_feedback(0.0, 0.0, false);
        assert_eq!(&up[16..], b"{\"type\":\"touch\",\"contacts\":[]}");
    }

    #[test]
    fn display_feedback_layout_and_stage_filter() {
        let r = display_feedback("playing");
        let n = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
        assert_eq!(n, r.len() - 4);
        assert_eq!(r[4], KIND_FEEDBACK);
        assert_eq!(&r[16..], b"{\"type\":\"display-status\",\"stage\":\"playing\"}");
        let bad = display_feedback("not a stage");
        assert_eq!(&bad[16..], b"{\"type\":\"display-status\",\"stage\":\"error\"}");
    }

    #[test]
    fn touch_state_machine_slot0() {
        let mut t = TouchState::new();
        assert_eq!(t.feed(3, 53, 100), None); // ABS_MT_POSITION_X
        assert_eq!(t.feed(3, 54, 200), None); // ABS_MT_POSITION_Y
        assert_eq!(t.feed(3, 57, 7), None); // TRACKING_ID >= 0 -> touching
        assert_eq!(t.feed(0, 0, 0), Some((100, 200, true))); // SYN_REPORT
        // events for slot 1 ignored
        assert_eq!(t.feed(3, 47, 1), None);
        assert_eq!(t.feed(3, 53, 999), None);
        assert_eq!(t.feed(0, 0, 0), Some((100, 200, true)));
        // back to slot 0: move
        assert_eq!(t.feed(3, 47, 0), None);
        assert_eq!(t.feed(3, 53, 300), None);
        assert_eq!(t.feed(0, 0, 0), Some((300, 200, true)));
        // release
        assert_eq!(t.feed(3, 57, -1), None);
        assert_eq!(t.feed(0, 0, 0), Some((300, 200, false)));
        // SYN_DROPPED while touching -> forced release, then swallow until SYN_REPORT
        assert_eq!(t.feed(3, 53, 10), None);
        assert_eq!(t.feed(3, 57, 5), None);
        assert_eq!(t.feed(0, 0, 0), Some((10, 200, true)));
        assert_eq!(t.feed(0, 3, 0), Some((10, 200, false)));
        assert_eq!(t.feed(3, 53, 11), None); // swallowed
        assert_eq!(t.feed(0, 0, 0), None); // sync restored
        assert_eq!(t.feed(0, 0, 0), Some((10, 200, false)));
    }

    #[test]
    fn touch_state_btn_touch_without_tracking_id() {
        let mut t = TouchState::new();
        assert_eq!(t.feed(3, 53, 50), None);
        assert_eq!(t.feed(3, 54, 60), None);
        assert_eq!(t.feed(1, 330, 1), None); // BTN_TOUCH down
        assert_eq!(t.feed(0, 0, 0), Some((50, 60, true)));
        assert_eq!(t.feed(1, 330, 0), None);
        assert_eq!(t.feed(0, 0, 0), Some((50, 60, false)));
    }

    #[test]
    fn touch_area_normalizes() {
        let a = TouchArea::parse("0,0,959,1279").unwrap();
        assert_eq!(a.normalize(0, 0), (0.0, 0.0));
        let (x, y) = a.normalize(959, 1279);
        assert!((x - 1.0).abs() < 1e-9 && (y - 1.0).abs() < 1e-9);
        let (x, y) = a.normalize(2000, -5);
        assert_eq!((x, y), (1.0, 0.0));
        assert!(TouchArea::parse("0,0,0,1").is_err());
        assert!(TouchArea::parse("a,b,c,d").is_err());
    }

    #[test]
    fn key_mapping() {
        assert_eq!(map_key(402), Some(9));
        assert_eq!(map_key(403), Some(8));
        assert_eq!(map_key(164), Some(7));
        assert_eq!(map_key(139), Some(0));
        assert_eq!(map_key(169), Some(10));
        assert_eq!(map_key(113), None);
    }

    #[test]
    fn evdev_decode_16_byte() {
        let mut b = [0u8; 16];
        b[8..10].copy_from_slice(&3u16.to_le_bytes());
        b[10..12].copy_from_slice(&53u16.to_le_bytes());
        b[12..16].copy_from_slice(&(0x1234_5678i32).to_le_bytes());
        assert_eq!(decode_event(&b), (3, 53, 0x1234_5678));
    }

    #[test]
    fn gst_bus_messages_are_classified() {
        use crate::{classify_gst_line, GstStage};
        // Real gst-launch 1.22 -m line shapes (structure string on the same line).
        // Captured from real gst-launch 1.22+ (`-m`): type name GstMessageStateChanged, lower-case state nicks.
        let playing = "Got message #56 from element \"pipeline0\" (state-changed): GstMessageStateChanged, old-state=(GstState)paused, new-state=(GstState)playing, pending-state=(GstState)void-pending;";
        let paused = "Got message #47 from element \"pipeline0\" (state-changed): GstMessageStateChanged, old-state=(GstState)ready, new-state=(GstState)paused, pending-state=(GstState)void-pending;";
        let upper = "Got message #42 from element \"pipeline0\" (state-changed): GstMessageState, old-state=(GstState)PAUSED, new-state=(GstState)PLAYING;";
        assert_eq!(classify_gst_line(upper), Some(GstStage::Playing));
        let err = "Got message #5 from element \"pipeline0\" (error): GstMessageError, gerror=(GError)NULL, debug=(string)NULL;";
        let eos = "Got message #99 from element \"pipeline0\" (eos): GstMessageEos, ...;";
        assert_eq!(classify_gst_line(playing), Some(GstStage::Playing));
        assert_eq!(classify_gst_line(paused), Some(GstStage::Prerolled));
        assert_eq!(classify_gst_line(err), Some(GstStage::Error));
        assert_eq!(classify_gst_line(eos), Some(GstStage::Eos));
        assert_eq!(classify_gst_line("Pipeline is PREROLLED ..."), Some(GstStage::Prerolled));
        assert_eq!(classify_gst_line("Setting pipeline to PLAYING ..."), None);
        // State changes of child elements do not count as pipeline readiness.
        let sink = "Got message #43 from element \"waylandsink0\" (state-changed): GstMessageState, old-state=(GstState)PAUSED, new-state=(GstState)PLAYING;";
        assert_eq!(classify_gst_line(sink), None);
        assert_eq!(classify_gst_line("[consumer] random text"), None);
    }
}

// ---------------------------------------------------------------------------
// Microphone uplink (kind 7 request -> kind 130 PCM records)
// ---------------------------------------------------------------------------

pub const KIND_MIC_PCM: u8 = 130;

/// Encode one kind 130 microphone record: payload is generation (u64 LE) + PCM16.
pub fn microphone_record(generation: u64, pcm: &[u8], pts_us: u64) -> Result<Vec<u8>, String> {
    if generation == 0 || pcm.is_empty() || pcm.len() > 16384 || pcm.len() % 2 != 0 {
        return Err("invalid microphone generation, timestamp or PCM".into());
    }
    let payload = 8 + pcm.len();
    let n = 12 + payload;
    let mut out = Vec::with_capacity(n);
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.push(KIND_MIC_PCM);
    out.push(0);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&pts_us.to_le_bytes());
    out.extend_from_slice(&generation.to_le_bytes());
    out.extend_from_slice(pcm);
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MicCtl {
    pub generation: u64,
    pub active: bool,
    pub sample_rate: u32,
    pub channels: u16,
}

fn json_value<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\"");
    let idx = s.find(&pat)?;
    let rest = s[idx + pat.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    Some(rest)
}

fn json_u64(s: &str, key: &str) -> Option<u64> {
    let r = json_value(s, key)?;
    let end = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
    if end == 0 {
        return None;
    }
    r[..end].parse().ok()
}

fn json_bool(s: &str, key: &str) -> Option<bool> {
    let r = json_value(s, key)?;
    if r.starts_with("true") {
        Some(true)
    } else if r.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Parse the kind 7 mic ctl JSON (`{"generation":N,"active":bool,"sample_rate":16000,"channels":1}`).
pub fn parse_mic_ctl(data: &[u8]) -> Option<MicCtl> {
    let s = std::str::from_utf8(data).ok()?;
    let generation = json_u64(s, "generation")?;
    let active = json_bool(s, "active")?;
    let sample_rate = json_u64(s, "sample_rate").unwrap_or(16000) as u32;
    let channels = json_u64(s, "channels").unwrap_or(1) as u16;
    Some(MicCtl { generation, active, sample_rate, channels })
}

/// Select one 48 kHz s16le channel, average triples and emit 20 ms mono frames.
/// All sample, partial-input and output storage is reused across calls.
pub struct MicDsp {
    hx: f32,
    hy: f32,
    acc: f32,
    nacc: u8,
    gain: f32,
    fixed_gain: f32,
    channel: usize,
    hpf: bool,
    rem: [u8; 8],
    used: usize,
    samples: [f32; 320],
    count: usize,
    frame: [u8; 640],
}

impl MicDsp {
    pub fn new(channel: usize, fixed_gain: f32) -> Self {
        Self::with_hpf(channel, fixed_gain, true)
    }

    pub fn with_hpf(channel: usize, fixed_gain: f32, hpf: bool) -> Self {
        Self {
            hx: 0.0, hy: 0.0, acc: 0.0, nacc: 0,
            gain: if fixed_gain > 0.0 { fixed_gain } else { 4.0 },
            fixed_gain, channel: channel.min(3), hpf,
            rem: [0; 8], used: 0, samples: [0.0; 320], count: 0, frame: [0; 640],
        }
    }

    fn high_pass(&mut self, x: f32, alpha: f32) -> f32 {
        self.hy = alpha * (self.hy + x - self.hx);
        self.hx = x;
        self.hy
    }

    pub fn process(&mut self, mut data: &[u8], mut emit: impl FnMut(&[u8])) {
        const LEGACY_ALPHA: f32 = 1.0 / (1.0 + 2.0 * std::f32::consts::PI * 80.0 / 48000.0);
        let off = self.channel * 2;
        while !data.is_empty() {
            let unit = if self.used == 0 && data.len() >= 8 {
                let (unit, rest) = data.split_at(8);
                data = rest;
                unit
            } else {
                let take = (8 - self.used).min(data.len());
                self.rem[self.used..self.used + take].copy_from_slice(&data[..take]);
                self.used += take;
                data = &data[take..];
                if self.used < 8 { break; }
                self.used = 0;
                &self.rem[..]
            };
            let x = i16::from_le_bytes([unit[off], unit[off + 1]]) as f32;
            let input = if self.hpf { x } else { self.high_pass(x, LEGACY_ALPHA) };
            self.acc += input;
            self.nacc += 1;
            if self.nacc < 3 { continue; }
            let mean = self.acc / 3.0;
            self.acc = 0.0;
            self.nacc = 0;
            let sample = if self.hpf {
                // 1 / (1 + 2*pi*120/16000). Keep transient headroom until after gain.
                self.high_pass(mean, 0.955)
            } else {
                mean.round().clamp(-32768.0, 32767.0)
            };
            self.samples[self.count] = sample;
            self.count += 1;
            if self.count == self.samples.len() {
                self.count = 0;
                self.render_frame();
                emit(&self.frame);
            }
        }
    }

    fn soft_limit(v: f32) -> f32 {
        let over = v.abs() - 28000.0;
        if over <= 0.0 { return v; }
        // Unit slope at the knee, asymptote at +/-32000.
        (28000.0 + 4000.0 * over / (over + 4000.0)).copysign(v)
    }

    fn legacy_limit(v: f32) -> f32 {
        let over = v.abs() - 24000.0;
        if over <= 0.0 { return v; }
        (24000.0 + (7000.0 * over / (over + 7000.0)).floor()).copysign(v)
    }

    fn render_frame(&mut self) {
        if !(self.fixed_gain > 0.0) {
            let mut sum_sq = 0.0f64;
            for &sample in &self.samples {
                let x = sample as f64;
                sum_sq += x * x;
            }
            let rms = (sum_sq / self.samples.len() as f64).sqrt() as f32;
            if rms > 30.0 {
                let desired = (3500.0 / rms).clamp(1.0, 40.0);
                let k = if desired < self.gain { 0.35 } else { 0.08 };
                self.gain = (self.gain + (desired - self.gain) * k).clamp(1.0, 40.0);
            }
        }
        for (&sample, out) in self.samples.iter().zip(self.frame.chunks_exact_mut(2)) {
            let v = sample * self.gain;
            let y = if self.hpf { Self::soft_limit(v).round() } else { Self::legacy_limit(v.round()) };
            out.copy_from_slice(&(y as i16).to_le_bytes());
        }
    }
}

#[cfg(test)]
mod mic_tests {
    use super::*;

    #[test]
    fn microphone_record_layout_matches_protocol() {
        let pcm = [1u8, 2, 3, 4];
        let r = microphone_record(7, &pcm, 0x0102030405060708).unwrap();
        assert_eq!(r.len(), 4 + 12 + 8 + 4);
        assert_eq!(&r[0..4], &((12u32 + 8 + 4).to_le_bytes()));
        assert_eq!(&r[4..8], &[130, 0, 0, 0]);
        assert_eq!(&r[8..16], &0x0102030405060708u64.to_le_bytes());
        assert_eq!(&r[16..24], &7u64.to_le_bytes());
        assert_eq!(&r[24..], &pcm);
        assert!(microphone_record(0, &pcm, 0).is_err());
        assert!(microphone_record(1, &[], 0).is_err());
        assert!(microphone_record(1, &[1, 2, 3], 0).is_err());
        assert!(microphone_record(1, &vec![0u8; 16386], 0).is_err());
    }

    #[test]
    fn mic_ctl_json_parses_generation_and_active() {
        let on = br#"{"generation":123456789,"active":true,"sample_rate":16000,"channels":1}"#;
        assert_eq!(parse_mic_ctl(on), Some(MicCtl { generation: 123456789, active: true, sample_rate: 16000, channels: 1 }));
        let off = br#"{"generation":5,"active":false}"#;
        assert_eq!(parse_mic_ctl(off), Some(MicCtl { generation: 5, active: false, sample_rate: 16000, channels: 1 }));
        assert!(parse_mic_ctl(b"not json").is_none());
    }

    fn capture(mut dsp: MicDsp, sample: impl Fn(usize) -> i16) -> Vec<i16> {
        let mut input = Vec::new();
        for i in 0..1920 {
            input.extend_from_slice(&sample(i).to_le_bytes());
            input.extend_from_slice(&[0; 6]);
        }
        let mut out = Vec::new();
        for chunk in input.chunks(113) {
            dsp.process(chunk, |frame| {
                assert_eq!(frame.len(), 640);
                out.extend(frame.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
            });
        }
        assert_eq!(out.len(), 640);
        out
    }

    #[test]
    fn mic_hpf_rejects_dc_across_frames() {
        let out = capture(MicDsp::new(0, 1.0), |_| 12000);
        assert_eq!(out[0], 11460);
        assert!(out[319..].iter().all(|v| v.unsigned_abs() <= 1));
    }

    #[test]
    fn mic_hpf_passes_one_khz() {
        let out = capture(MicDsp::new(0, 1.0), |i| {
            (12000.0 * (std::f64::consts::TAU * i as f64 / 48.0).sin()) as i16
        });
        let power = out[320..].iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / 320.0;
        let ratio = (2.0 * power).sqrt() / 12000.0;
        assert!((0.95..=1.02).contains(&ratio), "amplitude ratio {ratio}");
    }

    #[test]
    fn mic_limiter_preserves_polarity_and_compresses_smoothly() {
        assert_eq!(MicDsp::soft_limit(28000.0), 28000.0);
        assert_eq!(MicDsp::soft_limit(32000.0), 30000.0);
        let out = capture(MicDsp::new(0, 8.0), |i| if i / 3 % 2 == 0 { 32000 } else { -32000 });
        for pair in out.chunks_exact(2) {
            assert!((30000..32000).contains(&pair[0]));
            assert!((-31999..=-30000).contains(&pair[1]));
        }
    }

    #[test]
    fn mic_hpf_off_matches_legacy_pcm() {
        // Independent P2.5 reference, including quantization before fixed gain.
        let signal = |i: usize| ((i * 7919 % 64001) as i32 - 32000) as i16;
        let out = capture(MicDsp::with_hpf(0, 2.0, false), signal);
        let a = 1.0 / (1.0 + 2.0 * std::f32::consts::PI * 80.0 / 48000.0);
        let (mut hx, mut hy) = (0.0, 0.0);
        for (i, actual) in out.into_iter().enumerate() {
            let mut sum = 0.0;
            for j in 0..3 {
                let x = signal(3 * i + j) as f32;
                hy = a * (hy + x - hx);
                hx = x;
                sum += hy;
            }
            let v = (sum / 3.0).round().clamp(-32768.0, 32767.0) * 2.0;
            let over = v.abs() - 24000.0;
            let expected = if over > 0.0 {
                v.signum() * (24000.0 + (7000.0 * over / (over + 7000.0)).floor())
            } else { v };
            assert_eq!(actual, expected as i16, "sample {i}");
        }
    }

    #[test]
    fn mic_dsp_downmixes_4ch48k_to_640_byte_frames() {
        // 320 output samples at 16 kHz = 960 input 4ch/48k frames = 7680 bytes.
        let mut input = Vec::new();
        for i in 0..960 {
            let v = ((i as f32 * 0.1).sin() * 12000.0) as i16;
            input.extend_from_slice(&v.to_le_bytes()); // ch0 main mic
            input.extend_from_slice(&0i16.to_le_bytes());
            input.extend_from_slice(&(-v).to_le_bytes());
            input.extend_from_slice(&0i16.to_le_bytes());
        }
        // Split across arbitrary chunks (7 bytes leftovers must be preserved).
        let mut dsp = MicDsp::new(0, 0.0);
        let mut out = Vec::new();
        let mut calls = 0;
        for chunk in input.chunks(777) {
            dsp.process(chunk, |frame| { calls += 1; out.extend_from_slice(frame); });
        }
        assert_eq!(calls, 1);
        assert_eq!(out.len(), 640);
        assert!(out.iter().any(|b| *b != 0));
    }
}

// ---------------------------------------------------------------------------
// PulseAudio / aplay diagnostics and consumer -> receiver status feedback
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulseSource {
    pub name: String,
    pub sample_format: String,
    pub channels: u32,
    pub rate: u32,
    pub sample_spec: String,
}

/// Parse a PulseAudio sample specification such as `s16le 4ch 48000Hz`.
pub fn parse_sample_spec(spec: &str) -> Option<(String, u32, u32)> {
    let mut tokens = spec.split_whitespace();
    let format = tokens.next()?.to_string();
    let mut channels = None;
    let mut rate = None;
    for token in tokens {
        if let Some(n) = token.strip_suffix("ch") {
            if let Ok(v) = n.parse::<u32>() {
                channels = Some(v);
            }
        } else if let Some(n) = token.strip_suffix("Hz") {
            if let Ok(v) = n.parse::<u32>() {
                rate = Some(v);
            }
        }
    }
    Some((format, channels?, rate?))
}

/// Find the named source in `pactl list sources` output and record its actual format.
pub fn find_pulse_source(text: &str, device: &str) -> Option<PulseSource> {
    for block in text.split("Source #").skip(1) {
        let mut name = None;
        let mut spec = None;
        for line in block.lines() {
            let t = line.trim();
            if let Some(v) = t.strip_prefix("Name:") {
                if name.is_none() {
                    name = Some(v.trim().to_string());
                }
            } else if let Some(v) = t.strip_prefix("Sample Specification:") {
                if spec.is_none() {
                    spec = Some(v.trim().to_string());
                }
            }
        }
        let Some(name) = name else { continue };
        if name != device {
            continue;
        }
        let sample_spec = spec.unwrap_or_default();
        let (sample_format, channels, rate) = parse_sample_spec(&sample_spec).unwrap_or_default();
        return Some(PulseSource { name, sample_format, channels, rate, sample_spec });
    }
    None
}

impl Default for PulseSource {
    fn default() -> Self {
        Self { name: String::new(), sample_format: String::new(), channels: 0, rate: 0, sample_spec: String::new() }
    }
}

fn quoted_prop<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key} = \"");
    let idx = line.find(&needle)?;
    let rest = &line[idx + needle.len()..];
    let end = rest.find('"')?;
    let value = &rest[..end];
    if value.is_empty() || value.chars().any(|c| c.is_control()) { None } else { Some(value) }
}

/// Select an unmuted `Source Output` carrying a `connection_id`. Only streams
/// that look like the ER6 natp/VR voice source are accepted (application.name
/// contains natp/vr, or connection_id starts with VR:); unrelated unmuted
/// streams are skipped so other audio applications cannot donate their id.
/// Raw pactl output is never logged.
pub fn find_source_output_cid(text: &str) -> Option<String> {
    for block in text.split("Source Output #").skip(1) {
        let unmuted = block.lines().any(|l| l.trim() == "Mute: no");
        if !unmuted {
            continue;
        }
        let mut cid = None;
        let mut app = None;
        for line in block.lines() {
            if cid.is_none() {
                cid = quoted_prop(line, "connection_id").map(str::to_string);
            }
            if app.is_none() {
                app = quoted_prop(line, "application.name").map(str::to_string);
            }
        }
        let Some(cid) = cid else { continue };
        let app_l = app.unwrap_or_default().to_ascii_lowercase();
        let cid_l = cid.to_ascii_lowercase();
        if app_l.contains("natp") || app_l.contains("vr") || cid_l.starts_with("vr:") {
            return Some(cid);
        }
    }
    None
}

/// Positive aplay verbose marker printed only after the PCM device was opened
/// and its hardware setup was established. `aplay -v` on common ALSA versions
/// prints "Hardware PCM card ..." / "Its setup is:"; `--dump-hw-params` prints
/// "HW Params ...". None of these appear on an open failure.
pub fn is_aplay_opened_line(line: &str) -> bool {
    let l = line.trim_start().to_ascii_lowercase();
    if l.starts_with("its setup is:") || l.starts_with("hardware pcm card") {
        return true;
    }
    if l.starts_with("plug pcm:") {
        return l["plug pcm:".len()..].trim_start().starts_with("hardware pcm card");
    }
    l.starts_with("hardware params") || l.starts_with("hw params")
}

/// Classify PulseAudio client errors from stderr.
pub fn classify_pulse_error(stderr: &str) -> &'static str {
    let l = stderr.to_ascii_lowercase();
    if l.contains("permission denied") || l.contains("access denied") {
        "permission_denied"
    } else if l.contains("connection failure") || l.contains("connection refused") || l.contains("no such file") || l.contains("daemon") {
        "pulse_unavailable"
    } else {
        "pactl_failed"
    }
}

/// Classify ALSA `aplay` stderr lines. Device occupancy is reported separately
/// from mixer/route problems (the latter are the audio keeper's domain).
pub fn classify_aplay_line(line: &str) -> Option<&'static str> {
    let l = line.to_ascii_lowercase();
    if l.contains("device or resource busy") || l.contains("resource busy") || l.contains("device busy") {
        Some("device_busy")
    } else if l.contains("permission denied") || l.contains("access denied") {
        Some("permission_denied")
    } else if l.contains("no such file") || l.contains("no such device") {
        Some("device_missing")
    } else if l.contains("audio open error") || l.contains("open error") || l.contains("cannot open") || l.contains("failed to open") {
        Some("open_error")
    } else {
        None
    }
}

pub fn sanitize_reason(reason: &str) -> String {
    reason
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(40)
        .collect()
}

/// Consumer -> receiver microphone state notification (kind 129 JSON).
pub fn mic_status_feedback(stage: &str, generation: u64, reason: &str, attempts: u32, will_retry: bool) -> Vec<u8> {
    let stage = match stage {
        "starting" | "streaming" | "failed" | "stopped" => stage,
        _ => "failed",
    };
    let reason = sanitize_reason(reason);
    let retry = if will_retry { "true" } else { "false" };
    feedback_record(&format!(
        "{{\"type\":\"mic-status\",\"stage\":\"{stage}\",\"generation\":{generation},\"reason\":\"{reason}\",\"attempts\":{attempts},\"will_retry\":{retry}}}"
    ))
}

/// Consumer -> receiver audio pipeline state notification (kind 129 JSON).
pub fn audio_status_feedback(stage: &str, reason: &str) -> Vec<u8> {
    let stage = match stage {
        "alive" | "opened" | "error" | "exit" | "stopped" => stage,
        _ => "error",
    };
    let reason = sanitize_reason(reason);
    feedback_record(&format!("{{\"type\":\"audio-status\",\"stage\":\"{stage}\",\"reason\":\"{reason}\"}}"))
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    const SOURCES: &str = "Source #0\n\tState: SUSPENDED\n\tName: alsa_output.foo\n\tSample Specification: float32le 2ch 48000Hz\nSource #1\n\tState: RUNNING\n\tName: alsa_input.multicapture\n\tSample Specification: s16le 4ch 48000Hz\n\tMute: no\n";

    #[test]
    fn pulse_source_parses_actual_format() {
        let s = find_pulse_source(SOURCES, "alsa_input.multicapture").unwrap();
        assert_eq!(s.name, "alsa_input.multicapture");
        assert_eq!(s.sample_format, "s16le");
        assert_eq!(s.channels, 4);
        assert_eq!(s.rate, 48000);
        assert!(find_pulse_source(SOURCES, "missing").is_none());
        assert_eq!(parse_sample_spec("s16le 2ch 44100Hz"), Some(("s16le".into(), 2, 44100)));
        assert!(parse_sample_spec("garbage").is_none());
    }

    #[test]
    fn source_output_cid_skips_muted_blocks_and_uses_first_unmuted() {
        let out = "Source Output #1\n\tMute: yes\n\tProperties:\n\t\tconnection_id = \"WRONG:1\"\nSource Output #2\n\tMute: no\n\tProperties:\n\t\tapplication.name = \"vr\"\n\t\tconnection_id = \"VR:MIC-35\"\nSource Output #3\n\tMute: no\n\tProperties:\n\t\tconnection_id = \"SECOND:2\"\n";
        assert_eq!(find_source_output_cid(out), Some("VR:MIC-35".into()));
        let muted = "Source Output #1\n\tMute: yes\n\t\tconnection_id = \"MUTED:1\"\nSource Output #2\n\tMute: yes\n\t\tconnection_id = \"MUTED:2\"\n";
        assert_eq!(find_source_output_cid(muted), None);
        assert_eq!(find_source_output_cid(""), None);
        let unrelated = "Source Output #1\n\tMute: no\n\tProperties:\n\t\tapplication.name = \"music\"\n\t\tconnection_id = \"MUSIC:1\"\nSource Output #2\n\tMute: no\n\tProperties:\n\t\tapplication.name = \"natp.exe\"\n\t\tconnection_id = \"CUSTOM:9\"\n";
        assert_eq!(find_source_output_cid(unrelated), Some("CUSTOM:9".into()));
        let only_unrelated = "Source Output #1\n\tMute: no\n\tProperties:\n\t\tapplication.name = \"music\"\n\t\tconnection_id = \"MUSIC:1\"\n";
        assert_eq!(find_source_output_cid(only_unrelated), None);
    }

    #[test]
    fn aplay_errors_are_classified() {
        assert_eq!(classify_aplay_line("audio open error: Device or resource busy"), Some("device_busy"));
        assert_eq!(classify_aplay_line("audio open error: Permission denied"), Some("permission_denied"));
        assert_eq!(classify_aplay_line("audio open error: No such file or directory"), Some("device_missing"));
        assert_eq!(classify_aplay_line("audio open error: Invalid argument"), Some("open_error"));
        assert_eq!(classify_aplay_line("Playing raw data 'stdin' : Signed 16 bit"), None);
        assert!(is_aplay_opened_line("Hardware Params: Format: S16_LE"));
        assert!(is_aplay_opened_line("HW Params of device \"default\":"));
        assert!(!is_aplay_opened_line("unable to open hardware params"));
        assert!(!is_aplay_opened_line("cannot open hw params"));
        assert!(is_aplay_opened_line("Hardware PCM card 0 'rockchip' device 0 subdevice 0"));
        assert!(is_aplay_opened_line("  Hardware PCM card 0 'rockchip' device 0 subdevice 0"));
        assert!(is_aplay_opened_line("Plug PCM: Hardware PCM card 0 'rockchip' device 0 subdevice 0"));
        assert!(is_aplay_opened_line("  Its setup is:"));
        assert!(!is_aplay_opened_line("error: its setup is:"));
        assert!(!is_aplay_opened_line("audio open error: its setup is:"));
        assert!(!is_aplay_opened_line("Plug PCM: error: Hardware PCM card 0"));
        assert!(!is_aplay_opened_line("Plug PCM: unable to open hardware PCM card"));
        assert!(!is_aplay_opened_line("unable to open hardware PCM"));
        assert!(!is_aplay_opened_line("unable to open hardware PCM card"));
        assert!(!is_aplay_opened_line("audio open error: unable to open hardware PCM card"));
        assert!(!is_aplay_opened_line("Playing raw data 'stdin' : Signed 16 bit"));
        assert_eq!(classify_pulse_error("Connection failure: Connection refused"), "pulse_unavailable");
        assert_eq!(classify_pulse_error("Permission denied"), "permission_denied");
        assert_eq!(classify_pulse_error("weird error"), "pactl_failed");
    }

    #[test]
    fn status_feedback_layout_is_kind129_json() {
        let r = mic_status_feedback("streaming", 7, "source_missing", 2, true);
        assert_eq!(&r[0..4], &((r.len() - 4) as u32).to_le_bytes());
        assert_eq!(&r[4..8], &[129, 0, 0, 0]);
        assert_eq!(&r[8..16], &0u64.to_le_bytes());
        assert_eq!(
            &r[16..],
            br#"{"type":"mic-status","stage":"streaming","generation":7,"reason":"source_missing","attempts":2,"will_retry":true}"#
        );
        let bad = mic_status_feedback("bogus", 1, "bad reason\"\n", 1, false);
        assert_eq!(
            &bad[16..],
            br#"{"type":"mic-status","stage":"failed","generation":1,"reason":"badreason","attempts":1,"will_retry":false}"#
        );
        let a = audio_status_feedback("error", "device_busy");
        assert_eq!(&a[16..], br#"{"type":"audio-status","stage":"error","reason":"device_busy"}"#);
    }
}
