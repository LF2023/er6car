use super::*;

fn cli(line: &str) -> (u8, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let args: Vec<_> = line.split_whitespace().map(String::from).collect();
    let status = deliver(run(&args), &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn selftest_json() {
    let (code, out, err) = cli("--selftest --json");
    assert_eq!(code, 0);
    assert!(err.is_empty());
    assert_eq!(out.lines().count(), 1);
    assert!(out.contains("\"repeats\":1"));
    assert!(out.contains("\"switch_hint\":true"));
}

#[test]
fn mode_and_thresholds() {
    let (status, out, _) = cli("--mode carplay --call-active --call-mode native --selftest \
                                --long-ms 601 --debounce-ms 0");
    assert_eq!(status, 0);
    assert!(out.contains("\"target\":\"CarPlay\""));
    assert!(!out.contains("LongPress"));
}

#[test]
fn help_and_version() {
    assert!(cli("--help").1.contains("--replay"));
    assert!(cli("--json --version").1.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn invalid_invocation() {
    for line in ["", "--bad", "--replay", "--selftest --replay foo", "--selftest --selftest",
                 "--selftest --mode bad", "--selftest --mode", "--selftest --call-mode hicar"] {
        let (code, out, err) = cli(line);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.starts_with("{\"error\":"));
        assert_eq!(err.lines().count(), 1);
    }
}

#[test]
fn numeric_validation() {
    for value in ["-1", "+1", "4294967296", "x", ""] {
        assert_eq!(cli(&format!("--selftest --debounce-ms {value}")).0, 2);
    }
}

#[test]
fn no_path_disclosure() {
    let (code, _, err) = cli("--replay missing-example.bin");
    assert_eq!(code, 2);
    assert!(!err.contains("missing-example"));
}

#[test]
fn reject_nonlocal() {
    for path in ["../outside", "/absolute", "."] {
        assert!(read_local(path).is_err());
    }
}

#[test]
fn regular_file_replay() {
    let (code, out, _) = cli("--replay Cargo.toml --mode hicar");
    assert_eq!(code, 0);
    assert!(out.contains("\"records\":"));
}
