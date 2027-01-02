#![forbid(unsafe_code)]

use er6_sw_keys::{quote, replay, Config, Gesture, Mode, Target};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "er6-sw-keys (--replay FILE | --selftest) [--json] \
    [--mode native|hicar|carplay] [--call-active] [--call-mode native|hicar|carplay] \
    [--debounce-ms N] [--long-ms N] | --help | --version";
type ResultText = Result<String, &'static str>;

fn mode(arg: Option<&str>) -> Result<Mode, &'static str> {
    match arg {
        Some("native") => Ok(Mode::Native),
        Some("hicar") => Ok(Mode::HiCar),
        Some("carplay") => Ok(Mode::CarPlay),
        _ => Err("invalid mode"),
    }
}

fn millis(arg: Option<&str>) -> Result<u32, &'static str> {
    arg.filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse().ok()).ok_or("expected unsigned milliseconds")
}

// Only relative, regular files. Reject symlinks before following any component.
fn read_local(name: &str) -> Result<Vec<u8>, &'static str> {
    let error = "expected a local regular file";
    let mut path = PathBuf::new();
    for component in Path::new(name).components() {
        match component {
            Component::CurDir => continue,
            Component::Normal(part) => path.push(part),
            _ => return Err(error),
        }
        let kind = fs::symlink_metadata(&path).map_err(|_| error)?.file_type();
        if !kind.is_file() && !kind.is_dir() {
            return Err(error);
        }
    }
    if !path.is_file() {
        return Err(error);
    }
    fs::read(path).map_err(|_| "read failed")
}

fn selftest(cfg: &Config) -> ResultText {
    let mut bytes = Vec::new();
    for (ms, code, value) in [(0u32, 163u16, 1i32), (90, 163, 0),
                              (100, 373, 1), (500, 373, 2), (700, 373, 0)] {
        bytes.extend(1u32.to_le_bytes());
        bytes.extend((ms * 1000).to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(code.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    let report = replay(&bytes, cfg);
    let expected = match cfg.mode {
        Mode::Native => Target::Native,
        Mode::HiCar => Target::HiCar,
        Mode::CarPlay => Target::CarPlay,
    };
    if report.events.len() != 2 || report.stats.repeats != 1 || report.stats.anomalies() != 0
        || report.events[0].target != expected || report.events[0].duration_ms != 90
        || report.events[1].duration_ms != 600 || report.events[1].target != Target::Native
        || (report.events[1].gesture == Gesture::LongPress) != (cfg.long_ms <= 600)
    {
        return Err("selftest failed");
    }
    Ok(report.json())
}

fn run(args: &[String]) -> ResultText {
    let mut cfg = Config::default();
    let mut seen = BTreeSet::new();
    let mut file = None;
    let mut iter = args.iter().map(String::as_str);
    while let Some(arg) = iter.next() {
        if !seen.insert(arg) {
            return Err("duplicate option");
        }
        match arg {
            "--help" | "--version" if args.len() == 1 ||
                (args.len() == 2 && args.iter().any(|s| s == "--json")) => {
                let value = if arg == "--help" { HELP } else { env!("CARGO_PKG_VERSION") };
                return Ok(format!("{{\"{}\":{}}}", &arg[2..], quote(value)));
            }
            "--json" | "--selftest" => {}
            "--mode" => cfg.mode = mode(iter.next())?,
            "--call-active" => cfg.call_active = true,
            "--call-mode" => cfg.call_mode = Some(mode(iter.next())?),
            "--debounce-ms" => cfg.debounce_ms = millis(iter.next())?,
            "--long-ms" => cfg.long_ms = millis(iter.next())?,
            "--replay" => {
                file = Some(iter.next().filter(|p| !p.starts_with("--")).ok_or("missing file")?);
            }
            _ => return Err("invalid option combination"),
        }
    }
    if cfg.call_mode.is_some() && !cfg.call_active {
        return Err("--call-mode requires --call-active");
    }
    match (file, seen.contains("--selftest")) {
        (None, true) => selftest(&cfg),
        (Some(path), false) => Ok(replay(&read_local(path)?, &cfg).json()),
        _ => Err("choose exactly one of --replay or --selftest"),
    }
}

fn deliver(result: ResultText, mut out: impl Write, mut err: impl Write) -> u8 {
    let message = match result {
        Ok(json) if writeln!(out, "{json}").and_then(|_| out.flush()).is_ok() => return 0,
        Ok(_) => "output failed",
        Err(message) => message,
    };
    let _ = writeln!(err, "{{\"error\":{}}}", quote(message));
    2
}

fn main() -> ExitCode {
    let args: Result<Vec<_>, _> = std::env::args_os().skip(1).map(|a| a.into_string()).collect();
    let result = args.map_err(|_| "invalid encoding").and_then(|a| run(&a));
    ExitCode::from(deliver(result, io::stdout().lock(), io::stderr().lock()))
}

#[cfg(test)]
mod cli_tests;
