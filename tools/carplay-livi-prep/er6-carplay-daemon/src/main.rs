#![forbid(unsafe_code)]

use er6_carplay_daemon::pipeline::simulate;
use std::process::ExitCode;

const HELP: &str = "Usage: er6-carplay-daemon [--simulate-session | --simulate-faults | --help | --version]";

#[derive(Debug, PartialEq, Eq)]
enum Command { Help, Version, Simulate(bool) }

fn parse(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<Command, &'static str> {
    let Some(arg) = args.next() else { return Ok(Command::Help) };
    if args.next().is_some() { return Err("expected a single option"); }
    match arg.to_str() {
        Some("--help") => Ok(Command::Help),
        Some("--version") => Ok(Command::Version),
        Some("--simulate-session") => Ok(Command::Simulate(false)),
        Some("--simulate-faults") => Ok(Command::Simulate(true)),
        _ => Err("unknown option"),
    }
}

fn telemetry(faults: bool) -> std::io::Result<String> {
    let engine = simulate(faults)?;
    let m = engine.machine();
    let s = &engine.stats;
    let audit = m.history().iter().map(|t|
        format!(r#"{{"ms":{},"from":"{:?}","to":"{:?}"}}"#, t.at_ms, t.from, t.to)
    ).collect::<Vec<_>>().join(",");
    Ok(format!(
        concat!(
            r#"{{"dry_run":true,"faults":{},"ms":{},"state":"{:?}","#,
            r#""frames":{},"corrupt":{},"audio":{},"underruns":{},"touches":{},"#,
            r#""disconnects":{},"timeouts":{},"busy":{},"sessions":{},"audit":[{}]}}"#
        ),
        faults, m.now(), m.state(), s.frames, s.corrupt, s.audio, s.underruns,
        s.touches, s.disconnects, s.timeouts, s.busy, s.sessions, audit
    ))
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)) {
        Ok(Command::Help) => println!("{HELP}"),
        Ok(Command::Version) => println!("er6-carplay-daemon {}", env!("CARGO_PKG_VERSION")),
        Ok(Command::Simulate(faults)) => match telemetry(faults) {
            Ok(line) => println!("{line}"),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        },
        Err(e) => {
            eprintln!("{e}\n{HELP}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(args: &[&str]) -> Result<Command, &'static str> {
        parse(args.iter().copied().map(std::ffi::OsString::from))
    }

    #[test]
    fn empty_help() { assert_eq!(options(&[]), Ok(Command::Help)); }
    #[test]
    fn help() { assert_eq!(options(&["--help"]), Ok(Command::Help)); }
    #[test]
    fn version() { assert_eq!(options(&["--version"]), Ok(Command::Version)); }
    #[test]
    fn session() { assert_eq!(options(&["--simulate-session"]), Ok(Command::Simulate(false))); }
    #[test]
    fn faults() { assert_eq!(options(&["--simulate-faults"]), Ok(Command::Simulate(true))); }
    #[test]
    fn unknown() { assert!(options(&["--live"]).is_err()); }
    #[test]
    fn conflicting() { assert!(options(&["--simulate-session", "--simulate-faults"]).is_err()); }
    #[test]
    fn repeatable_json() {
        for faults in [false, true] {
            let json = telemetry(faults).unwrap();
            assert_eq!(json, telemetry(faults).unwrap());
            assert!(json.starts_with(r#"{"dry_run":true,"#));
            assert!(json.contains(r#""state":"Shutdown""#));
            assert!(json.ends_with("]}"));
        }
    }
}
