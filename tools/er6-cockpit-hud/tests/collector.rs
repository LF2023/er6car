#![forbid(unsafe_code)]
mod common;
use common::Fixture;
use er6_cockpit_hud::collector::collect;

#[test]
fn wired_usb() {
    let f = Fixture::new();
    f.write("tmp/hellocar.log", "transport_selected transport=usb_ncm\nwired_tcp_accept\nmedia_live\nbridge_stats fps=30 kbps=4500\nmic_phase=Ready");
    f.write("tmp/er6-projection.lock", "owner=HiCar");
    let s = collect(&f.0);
    assert_eq!(s.transport_selected, "usb_ncm");
    assert!(s.wired_tcp_accept && s.media_live);
    assert_eq!((s.fps, s.kbps), (Some(30), Some(4500)));
    assert_eq!((s.mic_phase, s.owner), ("Ready", "HiCar"));
}

#[test]
fn wireless_mate_80() {
    let f = Fixture::new();
    f.write("var/log/hellocar.log", "transport_selected usb_ncm\ntransport_selected=wifi model=Mate 80\nmedia_live=1");
    let s = collect(&f.0);
    assert_eq!(s.transport_selected, "wifi");
    assert!(s.media_live && !s.wired_tcp_accept);
    assert!(!s.events_json().contains("Mate"));
}

#[test]
fn carplay_lock() {
    let f = Fixture::new();
    f.write("tmp/er6-projection.lock/owner", "CarPlay\n");
    let s = collect(&f.0);
    assert!(s.lock_present);
    assert_eq!(s.owner, "CarPlay");
}

#[test]
fn opaque_lock() {
    let f = Fixture::new();
    f.write("tmp/er6-projection.lock", "opaque");
    assert_eq!(collect(&f.0).owner, "Unknown");
}

#[test]
fn empty_root() {
    let f = Fixture::new();
    let s = collect(&f.0);
    assert_eq!(s.owner, "Idle");
    assert!(!s.lock_present);
    assert_eq!(s.events_json(), "[]");
    assert_eq!(s.json(), r#"{"transport_selected":"unknown","wired_tcp_accept":false,"media_live":false,"bridge_stats":{"fps":null,"kbps":null},"mic_phase":"Unknown","trusted_peers":0,"wwan0":{"operstate":"unknown","carrier":null},"projection_lock":{"present":false,"owner":"Idle"}}"#);
}

#[test]
fn ignore_tbox() {
    let f = Fixture::new();
    f.write("sys/class/net/usb0/operstate", "up");
    f.write("sys/class/net/usb0/carrier", "1");
    let s = collect(&f.0);
    assert_eq!((s.operstate, s.carrier), ("unknown", None));
}

#[test]
fn cellular() {
    let f = Fixture::new();
    f.write("sys/class/net/wwan0/operstate", "up\n");
    f.write("sys/class/net/wwan0/carrier", "1\n");
    let s = collect(&f.0);
    assert_eq!((s.operstate, s.carrier), ("up", Some(true)));
}

#[test]
fn count_only() {
    let f = Fixture::new();
    f.write("trusted_peers", "anonymous-a\n# skip\nanonymous-b");
    let s = collect(&f.0);
    assert_eq!(s.trusted_peers, 2);
    assert!(!s.json().contains("anonymous"));
    assert_eq!(s.events_json(), "[]");
}

#[test]
fn last_forty() {
    let f = Fixture::new();
    f.write("hellocar.log", &format!("media_live\n{}mic_phase Ready", "other\n".repeat(39)));
    let s = collect(&f.0);
    assert_eq!(s.events.len(), 40);
    assert_eq!(s.events[39], "mic_phase=Ready");
    assert!(s.media_live && !s.events_json().contains("media_live"));
}

#[test]
fn latest_flags() {
    let f = Fixture::new();
    f.write("hellocar.log", "wired_tcp_accept media_live\nwired_tcp_accept=0 media_live=false");
    let s = collect(&f.0);
    assert!(!s.media_live && !s.wired_tcp_accept);
}

#[test]
fn truncated_line_ignored() {
    let f = Fixture::new();
    f.write("hellocar.log", &format!("{} media_live\nmic_phase Ready", "x".repeat(140 * 1024)));
    let s = collect(&f.0);
    assert!(!s.media_live);
    assert_eq!(s.mic_phase, "Ready");
}
