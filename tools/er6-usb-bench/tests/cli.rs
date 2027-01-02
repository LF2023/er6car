#![forbid(unsafe_code)]
use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_er6-usb-bench"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn selftest_json() {
    let out = invoke(&["--selftest", "--duration-ms", "125"]);
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert_eq!(s.lines().count(), 1);
    assert!(s.starts_with(r#"{"ok":true,"channels":["#));
    let ports: Vec<_> = s.split(r#""port":"#).skip(1).map(|p| &p[..4]).collect();
    assert_eq!(ports, ["4005", "4006", "4007", "4008"]);
    assert!(s.contains(r#""aggregate":{"#));
    for field in [
        "p50_us",
        "p95_us",
        "p99_us",
        "jitter_us",
        "throughput_mbps",
        "packets_sent",
        "packets_received",
    ] {
        assert_eq!(s.matches(field).count(), 5);
    }
}
#[test]
fn usage_error() {
    assert_eq!(invoke(&["--client"]).status.code(), Some(2));
}
#[test]
fn version() {
    assert_eq!(invoke(&["--version"]).stdout, b"er6-usb-bench 0.1.0\n");
}
#[test]
fn help() {
    assert!(String::from_utf8(invoke(&["--help"]).stdout)
        .unwrap()
        .contains("--selftest"));
}
