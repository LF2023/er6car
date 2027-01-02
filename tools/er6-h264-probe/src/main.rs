#![forbid(unsafe_code)]
use std::{ffi::OsString, fs, io::{self, Write}, process::ExitCode};
use er6_h264_probe::{analyze, selftest};

fn run(args: Vec<OsString>) -> Result<String, &'static str> {
    let mut it = args.into_iter();
    let mut json = false;
    let mut mode = None;
    let mut file = None;
    while let Some(arg) = it.next() {
        if arg == "--json" && !json {
            json = true;
            continue;
        }

        if mode.is_some() {
            return Err("invalid_arguments");
        }

        mode = Some(match arg.to_str() {
            Some("--analyze") => {
                let path = it.next().ok_or("missing_file")?;
                if path.is_empty() || path.to_string_lossy().starts_with("--") {
                    return Err("missing_file");
                }

                file = Some(path);
                0
            }

            Some("--help") => 1, Some("--version") => 2, Some("--selftest") => 3,
            _ => return Err("invalid_arguments")
        });
    }

    match mode {
        Some(0) => {
            let data = fs::read(file.ok_or("missing_file")?).map_err(|_| "read_failed")?;
            Ok(analyze(&data).json())
        }

        Some(1) => Ok(r#"{"usage":"er6-h264-probe [--json] (--analyze <file> | --selftest | --help | --version)"}"#.into()),
        Some(2) => Ok(format!(r#"{{"version":"{}"}}"#, env!("CARGO_PKG_VERSION"))),
        Some(3) if selftest() => Ok(r#"{"selftest":"ok"}"#.into()),
        Some(3) => Err("selftest_failed"),
        _ => Err("invalid_arguments")
    }
}

fn dispatch(args: Vec<OsString>, mut stdout: impl Write, mut stderr: impl Write) -> u8 {
    let err = match run(args) {
        Ok(line) => {
            if writeln!(stdout, "{line}").is_ok() {
                return 0;
            }

            "write_failed"
        }

        Err(e) => e
    };
    let _ = writeln!(stderr, r#"{{"error":"{err}"}}"#);
    2
}

fn main() -> ExitCode {
    dispatch(std::env::args_os().skip(1).collect(), io::stdout().lock(), io::stderr().lock()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cli(args: &[&str]) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = dispatch(args.iter().map(OsString::from).collect(), &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn self_test() {
        assert_eq!(cli(&["--selftest", "--json"]), (0, "{\"selftest\":\"ok\"}\n".into(), String::new()))
    }

    #[test]
    fn help() {
        assert!(cli(&["--json", "--help"]).1.contains("--analyze"))
    }

    #[test]
    fn version() {
        assert!(cli(&["--version"]).1.contains(env!("CARGO_PKG_VERSION")))
    }

    #[test]
    fn bad_args() {
        for args in [&[][..], &["--json"], &["--bad"], &["--help", "--version"], &["--json", "--json", "--help"], &["--analyze", "--json"]] {
            let (c, o, e) = cli(args);
            assert_eq!(c, 2);
            assert!(o.is_empty() && e.starts_with("{\"error\":") && e.lines().count() == 1)
        }
    }

    #[test]
    fn missing_file() {
        assert_eq!(cli(&["--analyze"]).2, "{\"error\":\"missing_file\"}\n")
    }

    #[test]
    fn read_error() {
        assert_eq!(cli(&["--analyze", "./missing-probe-input.h264"]).2, "{\"error\":\"read_failed\"}\n")
    }

    #[test]
    fn analyze_file() {
        let (c, o, e) = cli(&["--json", "--analyze", "Cargo.toml"]);
        assert_eq!(c, 0);
        assert!(o.contains("not_annex_b") && o.lines().count() == 1 && e.is_empty())
    }
}
