use super::*;
fn config(s: &str) -> Result<Config, String> {
    parse(s.split_whitespace().map(String::from))
}
#[test]
fn defaults() {
    assert_eq!(config("--server").unwrap().base, 4005);
}
#[test]
fn bind() {
    let c = config("--server --bind 192.168.66.100:65532").unwrap();
    assert_eq!(c.base, 65532);
    assert_eq!(c.mode, Mode::Server([192, 168, 66, 100].into()));
}
#[test]
fn ports() {
    for p in ["0", "65533", "65536", "-1"] {
        assert!(config(&format!("--server --base-port {p}")).is_err());
    }
}
#[test]
fn offline() {
    let c = config("--selftest --base-port 0").unwrap();
    assert!(c.json);
    assert_eq!(c.base, 0);
    assert!(config("--selftest --base-port 4005").is_err());
}
#[test]
fn custom() {
    let c=config("--client --target localhost --duration-ms 22 --video-kbps 3 --video-bytes 512 --base-port 1234 --json").unwrap();
    assert_eq!(
        (c.duration_ms, c.video_kbps, c.video_bytes, c.base),
        (22, 3, 512, 1234)
    );
    assert!(c.json);
}
#[test]
fn incomplete() {
    for arg in [
        "",
        "--client",
        "--client --target",
        "--server --bind",
        "--unknown",
    ] {
        assert!(config(arg).is_err());
    }
}
#[test]
fn conflict() {
    for arg in [
        "--client --server",
        "--server --bind 127.0.0.1:20 --base-port 20",
        "--selftest --json --json",
        "--selftest --target localhost",
    ] {
        assert!(config(arg).is_err());
    }
}
#[test]
fn bounds() {
    for arg in [
        "--duration-ms 0",
        "--video-kbps 0",
        "--video-bytes 1048577",
        "--duration-ms 60001",
    ] {
        assert!(config(&format!("--selftest {arg}")).is_err());
    }
}
