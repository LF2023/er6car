use super::*;

fn stamp(s: &str) -> i64 {
    parser::parse(s).unwrap().ms
}

fn analyze(inputs: &[&str]) -> Report {
    let mut c = Capture::default();
    for (source, text) in inputs.iter().enumerate() {
        c.read(source, text.as_bytes()).unwrap();
    }
    c.finish()
}

fn check_labels(s: &str, expected: &[&str]) {
    let report = analyze(&[s]);
    let e = &report.0.events[0];
    for &key in expected {
        assert!(e.has(key), "missing {key}");
    }
}

#[test]
fn epoch() {
    assert_eq!(stamp("1970-01-01T00:00:00Z"), 0);
}

#[test]
fn calendar() {
    assert_eq!(stamp("2024-03-01 00:00:00.123") - stamp("2024-02-28T23:59:59Z"), 86_401_123);
}

#[test]
fn journal_offset() {
    assert_eq!(stamp("1970-01-01T08:00:00.053923+0800 host"), 53);
    assert_eq!(stamp("1969-12-31T23:00:00-01:00"), 0);
}

#[test]
fn syslog() {
    assert_eq!(stamp("Jan  2 00:00:00 host") - stamp("Jan  1 23:59:59.9 host"), 100);
}

#[test]
fn bracketed() {
    assert_eq!(stamp("[ 1234.56789] usb"), 1_234_567);
}

#[test]
fn milliseconds() {
    assert_eq!(stamp("ms=12345 test"), 12345);
    assert_eq!(stamp("[ms=123]"), 123);
}

#[test]
fn invalid_dates() {
    for s in ["2023-02-29 00:00:00", "2025-13-01T00:00:00Z", "Feb 30 12:30:30",
              "Jan  1 24:00:00", "ms=-1", "[1.x]", "[99999999999999999999.9]", "中🦀文"] {
        assert!(parser::parse(s).is_none());
    }
}

#[test]
fn year_rollover() {
    let r = analyze(&["Dec 31 23:59:59 wired_tcp_accept", "2026-01-01 00:00:00 auth ok"]);
    assert_eq!(r.durations().collect::<Vec<_>>(), [1000]);
}

#[test]
fn dual_clock_anchor() {
    let r = analyze(&["2025-01-01 00:00:00 [2.000] clock\n[2.050] wired_tcp_accept",
                      "2025-01-01T00:00:00.070Z HiChain success"]);
    assert_eq!(r.durations().next(), Some(20));
}

#[test]
fn separate_clocks() {
    let r = analyze(&["2025-01-01T00:00:00Z wired_tcp_accept", "ms=5 auth ok"]);
    assert_eq!(r.durations().next(), None);
}

#[test]
fn sorted_ties() {
    let mut c = Capture::default();
    c.read(3, &b"ms=3 auth"[..]).unwrap();
    c.read(1, &b"ms=3 mic1\nms=3 video_error"[..]).unwrap();
    c.read(2, &b"ms=1 auth"[..]).unwrap();
    c.read(0, &b"ms=2 auth"[..]).unwrap();
    let r = c.finish();
    let keys: Vec<_> = r.0.events.iter().map(|e| (e.source, e.line)).collect();
    assert_eq!(keys, [(2,1), (0,1), (1,1), (1,2), (3,1)]);
}

#[test]
fn handshake_across_logs() {
    let r = analyze(&["[1.300] usb_connection: true", "[1.100] transport_selected: usb_ncm",
                      "[1.150] CCMP kind=0 ch=6 biz=19 oper_type=1", "[1.000] wired_tcp_accept"]);
    assert_eq!(r.durations().next(), Some(300));
}

#[test]
fn handshake_fields() {
    check_labels("CCMP kind=0 ch=6 biz=20 oper_type=1", &["ccmp","kind=0","ch=6","biz=20","oper_type=1"]);
    assert!(analyze(&["kind=01 ch=61 biz=190 oper_type=10"]).0.events.is_empty());
}

#[test]
fn retries() {
    let r = analyze(&["ms=1 wired_tcp_accept\nms=2 auth failed\nms=3 auth ok\nms=5 wired_tcp_accept\nms=9 HiChain success\nms=12 usb_connection: true"]);
    assert_eq!(r.durations().collect::<Vec<_>>(), [4]);
}

#[test]
fn disconnected_handshake() {
    let r = analyze(&["ms=1 wired_tcp_accept\nms=3 disconnect\nms=9 auth success"]);
    assert_eq!(r.durations().next(), None);
}

#[test]
fn rtsp_inline() {
    check_labels("hisight RTSP/1.0 200 OK RTSP/1.0 200 OK CSeq: 7", &["hisight","duplicate_rtsp_status","cseq"]);
}

#[test]
fn rtsp_multiline() {
    let r = analyze(&["RTSP/1.0 200 OK\nCSeq: 1\nRTSP/1.0 200 OK\nCSeq: 1"]);
    assert_eq!(r.faults()["duplicate_rtsp_status"], 1);
}

#[test]
fn separate_responses() {
    let r = analyze(&["RTSP/1.0 200 OK CSeq: 1\nRTSP/1.0 200 OK CSeq: 2"]);
    assert!(r.faults().is_empty());
}

#[test]
fn video() {
    let r = analyze(&["video_prerolled\nvideo_playing\nvideo_error\npipeline_blocked_restart"]);
    assert_eq!(r.0.events.len(), 4);
    assert_eq!(r.faults().len(), 2);
}

#[test]
fn mic() {
    let r = analyze(&["mic1 msdp_trigger_method: OPTIONS\nCryptoSwitch AudioParameter\nmicrophone_ready\nmic_streaming=true\nmic_streaming=false"]);
    let events = &r.0.events;
    assert!(events[0].has("msdp_trigger_method: OPTIONS"));
    assert!(events[1].has("cryptoswitch") && events[1].has("audioparameter"));
    assert!(events[2].has("microphone_ready"));
    assert!(events[3].has("mic_streaming") && events[4].has("mic_stopped"));
}

#[test]
fn audio_faults() {
    assert_eq!(analyze(&["xrun\nunderrun"]).faults().len(), 2);
}

#[test]
fn wwan_cycle() {
    let r = analyze(&["ms=1 hwnearby cdc_ncm wwan0 carrier=1 operstate=up\nms=6 link_down",
                      "ms=9 disconnect\nms=40 wwan0 reconnect"]);
    let events = &r.0.events;
    assert!(events[0].has("wwan0_up"));
    assert!(events[1].has("wwan0_interruption"));
    assert!(events[3].has("wwan0_recovered"));
    assert_eq!(events[3].duration, Some(34));
}

#[test]
fn usb_isolation() {
    let r = analyze(&["ms=1 wwan0 carrier=1\nms=2 usb0 blocked ignored disconnect\nms=4 timeout"]);
    assert!(r.0.events[1].has("usb0_blocked") && r.0.events[1].has("usb0_ignored"));
    assert!(!r.0.events[1].has("wwan0_interruption"));
    assert!(r.0.events[2].has("wwan0_interruption"));
}

fn private(extra: &str) {
    let r = analyze(&[&format!("ms=1 mic1 {extra}")]);
    let clean = analyze(&["ms=1 mic1"]);
    assert_eq!(r.json(), clean.json());
    assert_eq!(r.markdown(), clean.markdown());
}

#[test]
fn mac_forms() {
    private(&format!("02:00:00:{} 02-00-00-{} 0200.0011.2233 020000112233", "11:22:33", "11-22-33"));
}

#[test]
fn bluez() {
    private(&format!("/org/bluez/hci0/dev_{}_{}", "02_00_00", "11_22_33"));
}

#[test]
fn vin() {
    private(&format!("VIN=TEST12345{}", "6789ABCD"));
}

#[test]
fn serial() {
    private(&format!("serial_{}: ABC-12345 sn=TEST_003 serial=000001", "number"));
}

#[test]
fn secrets() {
    private(&format!("PIN: 1234 pass{}=\"hidden data\" P{}=test123 private_key=topsecret", "word", "SK"));
}

#[test]
fn pem() {
    let r = analyze(&[&format!("-----BEGIN {0}-----\nms=5 auth\n-----END {0}-----\nmic1", "PRIVATE KEY")]);
    assert_eq!(r.0.events.len(), 1);
    assert!(r.0.events[0].has("mic1"));
}

#[test]
fn line_limit() {
    let r = analyze(&[&format!("video_error {}timeout\nmic1", "x".repeat(MAX_LINE*4))]);
    assert_eq!(r.0.skipped, 1);
    assert_eq!(r.0.events.len(), 1);
    assert_eq!(r.0.events[0].line, 2);
}

#[test]
fn invalid_utf8() {
    let mut c = Capture::default();
    c.read(0, &b"\xff video_error\r\n"[..]).unwrap();
    assert_eq!(c.events.len(), 1);
}

#[test]
fn event_limit() {
    let r = analyze(&[&"mic1\n".repeat(LIMIT+1)]);
    assert!(r.0.truncated);
    assert_eq!(r.0.events.len(), LIMIT);
}

#[test]
fn missing_optional() {
    let mut c = Capture::default();
    let dir = std::env::temp_dir().join(format!("er6-synthetic-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let p = dir.join(LOGS[1]);
    std::fs::write(&p, "ms=10 mic1").unwrap();
    let result = c.directory(&dir);
    let bad = c.directory(&p);
    std::fs::remove_file(p).unwrap();
    std::fs::remove_dir(dir).unwrap();
    result.unwrap();
    assert_eq!(c.files, 1);
    assert!(bad.is_err());
}

#[test]
fn json_empty() {
    assert_eq!(Capture::default().finish().json(), r#"{"files_read":0,"total_events":0,"oversized_lines":0,"truncated":false,"handshake_durations_ms":[],"anomalies":{},"timeline":[]}"#);
}

#[test]
fn special_characters() {
    private("\"quoted\" | \\ \u{0001} \t 🦀");
}

#[test]
fn markdown() {
    let md = analyze(&["ms=5 video_error\nms=1 mic1"]).markdown();
    assert!(md.contains("Root-cause") && md.contains("| Clock |"));
    assert!(md.find("| mic1 |") < md.find("| video_error |"));
}

#[test]
fn consumer_stages() {
    check_labels("stage video=playing stage mic=streaming", &["video_playing", "mic_streaming"]);
    check_labels("stage video=error", &["video_error"]);
    check_labels("stage video=prerolled", &["video_prerolled"]);
}

#[test]
fn prefixed_ms() {
    assert_eq!(stamp("[INFO] ms=65 mic1"), 65);
    assert!(parser::parse("video_error duration_ms=90").is_none());
}

#[test]
fn resumed_link_can_drop_again() {
    let r = analyze(&["ms=1 wwan0 link_down\nms=5 reconnect\nms=8 disconnect"]);
    assert_eq!(r.faults()["wwan0_interruption"], 2);
}

#[test]
fn stopped_is_not_streaming() {
    let r = analyze(&["mic_streaming: false"]);
    assert!(!r.0.events[0].has("mic_streaming"));
    assert!(r.0.events[0].has("mic_stopped"));
}

#[test]
fn secrets_are_not_clock_anchors() {
    let pw = format!("auth pass{}: ms=5678", "word");
    for s in ["mic1 PIN: [1234]", pw.as_str(), "serial: [1234.567] timeout",
              "[123456] mic1", "INFO pin: ms=1234 timeout"] {
        assert!(parser::parse(s).is_none());
    }
}

#[test]
fn multiple_handshakes() {
    let r = analyze(&["ms=1 wired_tcp_accept\nms=6 auth success\nms=11 wired_tcp_accept\nms=22 usb_connection: true"]);
    assert_eq!(r.durations().collect::<Vec<_>>(), [5, 11]);
}
