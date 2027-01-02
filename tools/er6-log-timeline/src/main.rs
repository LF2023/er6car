#![forbid(unsafe_code)]
use er6_log_timeline::{Capture, selftest};
use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};

const HELP: &str = "Usage: er6-log-timeline [--format md|json | --json] (--dir DIR | DIR | FILE...)\n       er6-log-timeline --selftest | --help | --version";

#[derive(Debug, PartialEq)]
enum Action { Help, Version, Selftest, Run { json: bool, dir: Option<PathBuf>, paths: Vec<PathBuf> } }

fn parse(args: impl IntoIterator<Item=OsString>) -> Result<Action, ()> {
    let mut args = args.into_iter();
    let mut paths = Vec::new();
    let mut dir = None;
    let mut json = false;
    let mut literal = false;
    while let Some(a) = args.next() {
        if literal { paths.push(a.into()); continue }
        match a.to_str() {
            Some("--") => literal = true,
            Some("--help"|"-h") => return Ok(Action::Help),
            Some("--version"|"-V") => return Ok(Action::Version),
            Some("--selftest") if dir.is_none() && paths.is_empty() && args.next().is_none() => return Ok(Action::Selftest),
            Some("--dir") if dir.is_none() => {
                let d = args.next().ok_or(())?;
                if d.to_string_lossy().starts_with('-') || d.is_empty() { return Err(()) }
                dir = Some(d.into())
            }
            Some("--json") => json = true,
            Some("--format") => json = match args.next().as_deref().and_then(|v| v.to_str()) {
                Some("json") => true, Some("md") => false, _ => return Err(())
            },
            Some(s) if s.starts_with('-') || s.is_empty() => return Err(()),
            _ => paths.push(a.into())
        }
    }
    if (dir.is_some() && !paths.is_empty()) || (dir.is_none() && paths.is_empty()) { return Err(()) }
    Ok(Action::Run { json, dir, paths })
}

fn run() -> Result<(), &'static str> {
    match parse(env::args_os().skip(1)).map_err(|_| HELP)? {
        Action::Help => println!("{HELP}"),
        Action::Version => println!("er6-log-timeline {}", env!("CARGO_PKG_VERSION")),
        Action::Selftest => if selftest() { println!("selftest OK") } else { return Err("selftest failed") },
        Action::Run { json, dir, paths } => {
            let mut c = Capture::default();
            if let Some(d) = dir { c.directory(&d).map_err(|_| "Cannot read directory")? }
            else if paths.len() == 1 && (paths[0].is_dir() || (!paths[0].exists() && paths[0].extension() != Some("log".as_ref()))) {
                c.directory(&paths[0]).map_err(|_| "Cannot read directory")?
            } else {
                for p in paths { c.file(&p).map_err(|_| "Cannot read file")? }
            }
            let report = c.finish();
            println!("{}", if json { report.json() } else { report.markdown() });
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(msg) => { eprintln!("{msg}"); ExitCode::from(2) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cli(args: &[&str]) -> Result<Action, ()> { parse(args.iter().map(OsString::from)) }
    #[test]
    fn options() { assert_eq!(cli(&["--dir", "logs", "--format", "json"]), Ok(Action::Run { json: true, dir: Some("logs".into()), paths: vec![] })) }
    #[test]
    fn alias() { assert_eq!(cli(&["a.log", "--json"]), cli(&["--format", "json", "a.log"])) }
    #[test]
    fn default_md() { assert_eq!(cli(&["logs"]), cli(&["--format", "md", "logs"])) }
    #[test]
    fn bad_args() { for args in [&[][..], &["--dir"], &["--format", "xml"], &["--bad"], &["--dir", "d", "a"]] { assert!(cli(args).is_err()) } }
    #[test]
    fn builtin() { assert_eq!(cli(&["--selftest"]), Ok(Action::Selftest)); assert!(selftest()) }
    #[test]
    fn info() { assert_eq!(cli(&["--version"]), Ok(Action::Version)); assert_eq!(cli(&["--help"]), Ok(Action::Help)) }
}
