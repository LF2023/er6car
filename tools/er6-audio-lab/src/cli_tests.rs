use super::*;

fn args(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(|&s| OsString::from(s)).collect()
}

fn no_io(parts: &[&str]) -> Result<String, &'static str> {
    run(&args(parts), |_| panic!("unexpected file access"))
}

#[test]
fn missing_arguments() {
    assert!(no_io(&[]).is_err());
    assert!(no_io(&["--analyze"]).is_err());
    assert!(no_io(&["--echo", "a"]).is_err());
}

#[test]
fn extra_arguments() {
    assert!(no_io(&["--selftest", "extra"]).is_err());
    assert!(no_io(&["--analyze", "a", "b"]).is_err());
    assert!(no_io(&["--echo", "a", "b", "c"]).is_err());
}

#[test]
fn unknown_option() {
    assert!(no_io(&["--unknown"]).is_err());
}

#[test]
fn help_and_version() {
    assert!(no_io(&["--help"]).unwrap().contains("--echo"));
    assert_eq!(no_io(&["--version"]).unwrap(), r#"{"version":"0.1.0"}"#);
}

#[test]
fn golden_selftest() {
    for _ in 0..2 {
        assert_eq!(no_io(&["--selftest"]).unwrap(),
            r#"{"selftest":"ok","verdicts":6,"echo_delay_ms":60}"#);
    }
}

#[test]
fn silent_json() {
    let json = run(&args(&["--analyze", "mic"]), |_| {
        Ok(Wav { rate: 8000, channels: 1, samples: vec![0; 160] })
    }).unwrap();
    assert!(json.contains(r#""verdict":"SilentMic""#));
    assert!(json.contains(r#""dropouts":1"#));
    assert!(!json.contains("inf") && !json.contains("NaN"));
}

#[test]
fn echo_format_guard() {
    for (rate, channels) in [(16000, 1), (8000, 2)] {
        let result = run(&args(&["--echo", "ref", "mic"]), |path| {
            let (rate, channels) = if path == "mic" { (rate, channels) } else { (8000, 1) };
            Ok(Wav { rate, channels, samples: vec![0; 800] })
        });
        assert_eq!(result.unwrap_err(), "echo requires equal-rate mono WAVs");
    }
}

#[test]
fn echo_json() {
    let json = run(&args(&["--echo", "ref", "mic"]), |_| {
        Ok(Wav { rate: 8000, channels: 1, samples: synth::noise(800, 5, 1000) })
    }).unwrap();
    assert_eq!(json, r#"{"delay_ms":0.000,"strength":1.000000,"detected":true}"#);
}
