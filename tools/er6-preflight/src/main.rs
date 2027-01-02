#![forbid(unsafe_code)]

use er6_preflight::{inspect, selftest, Options, Root};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "er6-preflight [--root DIR] [--json] [--min-data-mb N] [--warn-data-mb N]
              [--df-snapshot FILE] [--alsa-snapshot FILE] [--hellocar-state FILE]
              --selftest | --help | --version
默认根 /，阈值 256 和 512 MiB，快照路径受根目录限制。";

fn execute(args: impl Iterator<Item = String>) -> Result<(u8, String), ()> {
    let mut args = args.peekable();
    let mut base = String::from("/");
    let mut options = Options::default();
    let mut test = false;
    let mut custom = false;
    while let Some(flag) = args.next() {
        let mut value = || args.next().filter(|s| !s.is_empty() && !s.starts_with("--")).ok_or(());
        match flag.as_str() {
            "--help" => return Ok((0, HELP.into())),
            "--version" => return Ok((0, concat!("er6-preflight ", env!("CARGO_PKG_VERSION")).into())),
            "--json" => continue,
            "--selftest" => { test = true; continue; }
            "--root" => base = value()?,
            "--min-data-mb" => options.min = value()?.parse().map_err(|_| ())?,
            "--warn-data-mb" => options.warn = value()?.parse().map_err(|_| ())?,
            "--df-snapshot" => options.df = Some(value()?),
            "--alsa-snapshot" => options.alsa = Some(value()?),
            "--hellocar-state" => options.state = Some(value()?),
            _ => return Err(()),
        }
        custom = true;
    }
    if options.min > options.warn || (custom && test) { return Err(()); }
    let report = if test {
        selftest().map_err(|_| ())?
    } else {
        let dir = Path::new(&base);
        let root = Root::new(dir).map_err(|_| ())?;
        for path in [&mut options.df, &mut options.alsa, &mut options.state].into_iter().flatten() {
            let p = Path::new(path);
            if p.is_absolute() {
                let full = std::env::current_dir().map_err(|_| ())?.join(dir);
                *path = p.strip_prefix(full).map_err(|_| ())?.to_str().ok_or(())?.to_owned();
            }
        }
        inspect(&root, &options).map_err(|_| ())?
    };
    Ok((report.exit_code(), report.json()))
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).map(|s| s.into_string()).collect::<Result<Vec<_>, _>>();
    let Ok((code, text)) = args.map_err(|_| ()).and_then(|a| execute(a.into_iter())) else {
        let _ = writeln!(io::stderr(), "参数错误或无法读取根目录、指定快照或自检数据");
        return ExitCode::from(2);
    };
    let mut out = io::stdout().lock();
    if writeln!(out, "{text}").and_then(|_| out.flush()).is_err() { return ExitCode::from(2); }
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn code(args: &str) -> u8 {
        execute(args.split_whitespace().map(String::from)).map_or(2, |v| v.0)
    }
    #[test] fn help() { assert_eq!(code("--help"), 0); }
    #[test] fn version() { assert_eq!(code("--version"), 0); }
    #[test] fn invalid() { assert_eq!(code("--bogus"), 2); }
    #[test] fn missing_arg() { assert_eq!(code("--root"), 2); }
    #[test] fn negative() { assert_eq!(code("--min-data-mb -1"), 2); }
    #[test] fn reversed() { assert_eq!(code("--warn-data-mb 255"), 2); }
    #[test] fn missing_snapshot() { assert_eq!(code("--root . --alsa-snapshot no-such-file"), 2); }
    #[test] fn missing_backup() { assert_eq!(code("--root . --json"), 1); }
    #[test] fn isolated() { assert_eq!(code("--selftest --root ."), 2); }
    #[test] fn self_test() { assert_eq!(code("--selftest --json"), 0); }
}
