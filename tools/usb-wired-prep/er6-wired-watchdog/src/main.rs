#![forbid(unsafe_code)]

mod health;
mod journal;
mod probe;

use health::{Action, Monitor, Plan};
use journal::Journal;
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

const HELP: &str = "er6-wired-watchdog [--once] [--simulate] [--net-root PATH]
    [--dry-run] [--apply] [--flush-on-stall] [--help] [--version]
Default: dry-run, sample every second. Simulation and custom roots are read-only.
--apply emits wireless fallback requests on stdout. --flush-on-stall additionally
enables backed-up IPv4 address removal on wwan0 for persistent RX stalls.";

#[derive(Default)]
struct Options {
    once: bool,
    simulate: bool,
    root: Option<PathBuf>,
    apply: bool,
    dry: bool,
    flush: bool,
    info: Option<&'static str>,
}

impl Options {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, &'static str> {
        let mut opts = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--once" => opts.once = true,
                "--simulate" => opts.simulate = true,
                "--apply" => opts.apply = true,
                "--dry-run" => opts.dry = true,
                "--flush-on-stall" => opts.flush = true,
                "--net-root" if opts.root.is_none() => {
                    let path = args.next().filter(|p| !p.is_empty() && !p.starts_with('-'))
                        .ok_or("missing net root")?;
                    opts.root = Some(path.into());
                }
                "--help" => opts.info = Some(HELP),
                "--version" => opts.info = Some(concat!("er6-wired-watchdog ", env!("CARGO_PKG_VERSION"))),
                _ => return Err("invalid option"),
            }
        }
        Ok(opts)
    }

    fn enabled(&self) -> bool {
        self.apply && !self.dry && !self.simulate && self.root.is_none() && self.info.is_none()
    }
}

fn media(value: &str, age: Duration) -> Option<bool> {
    if age > Duration::from_secs(2) {
        return None;
    }
    match value.trim() {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

fn session_media() -> Option<bool> {
    use std::io::Read;
    let file = fs::File::open("/run/er6-media-live").ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 3 {
        return None;
    }
    let mut value = String::new();
    file.take(4).read_to_string(&mut value).ok()?;
    media(&value, metadata.modified().ok()?.elapsed().ok()?)
}

#[cfg(target_os = "linux")]
fn flush_ipv4() -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::process::{Command, Stdio};

    probe::guard(probe::TARGET)?;
    let ip = |op: &str| {
        let mut command = Command::new("/sbin/ip");
        command.args(["-4", "address", op, "dev", probe::TARGET, "scope", "global"])
            .stdin(Stdio::null()).stderr(Stdio::null());
        command
    };
    let saved = ip("save").output()?;
    if !saved.status.success() || saved.stdout.len() <= 4 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600)
        .open("/run/er6-wwan0.addr")?;
    file.write_all(&saved.stdout)?;
    file.sync_all()?;
    if !ip("flush").stdout(Stdio::null()).status()?.success() {
        return Err(io::ErrorKind::Other.into());
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn flush_ipv4() -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

fn execute(opts: &Options, plan: Plan, out: &mut impl Write) -> io::Result<()> {
    if !opts.enabled() {
        return Ok(());
    }
    probe::guard(probe::TARGET)?;
    match plan.action {
        Action::None => Ok(()),
        Action::LogWarning => writeln!(io::stderr(), "wired health warning"),
        Action::FlushWwan0Addr | Action::TriggerWirelessFallback => {
            writeln!(out, r#"{{"request":"TriggerWirelessFallback"}}"#)?;
            out.flush()?;
            if plan.action == Action::FlushWwan0Addr && opts.flush {
                flush_ipv4()?;
            }
            Ok(())
        }
    }
}

fn simulate(once: bool, monitor: &mut Monitor, log: &mut Journal) -> io::Result<()> {
    for (i, rx) in [1, 2, 2, 2, 2, 2, 3].into_iter().enumerate() {
        let ms = if i == 6 { 65_000 } else { i as u64 * 1000 };
        let sample = probe::Sample { up: true, carrier: true, rx, ..Default::default() };
        log.push(ms, monitor.tick(ms, Some(sample), Some(false)), true);
        if once { break; }
    }
    writeln!(io::stdout(), "{}", log.json())
}

fn run(opts: Options) -> io::Result<()> {
    if let Some(info) = opts.info {
        return writeln!(io::stdout(), "{info}");
    }
    let mut monitor = Monitor::default();
    monitor.allow_flush = opts.flush;
    let mut log = Journal::default();
    if opts.simulate {
        return simulate(opts.once, &mut monitor, &mut log);
    }
    let root = opts.root.clone().unwrap_or_else(|| "/sys/class/net".into());
    let start = Instant::now();
    let mut out = io::stdout();
    loop {
        let sample = probe::read(&root).ok();
        let live = if opts.root.is_none() {
            session_media()
        } else {
            None
        };
        let ms = start.elapsed().as_millis() as u64;
        let plan = monitor.tick(ms, sample, live);
        log.push(ms, plan, !opts.enabled());
        writeln!(out, "{}", log.latest())?;
        execute(&opts, plan, &mut out)?;
        if opts.once { return Ok(()); }
        thread::sleep(Duration::from_secs(1));
    }
}

fn main() -> ExitCode {
    match Options::parse(env::args().skip(1)) {
        Err(msg) => {
            eprintln!("{msg}; see --help");
            ExitCode::from(2)
        }
        Ok(opts) => match run(opts) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => {
                eprintln!("output or recovery failed; check backup before retrying");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use health::State;

    fn parse(args: &str) -> Result<Options, &'static str> {
        Options::parse(args.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn dry_by_default() { assert!(!parse("").unwrap().enabled()); }
    #[test]
    fn apply_explicit() { assert!(parse("--apply").unwrap().enabled()); }
    #[test]
    fn dry_first() { assert!(!parse("--dry-run --apply").unwrap().enabled()); }
    #[test]
    fn dry_last() { assert!(!parse("--apply --dry-run").unwrap().enabled()); }
    #[test]
    fn simulation_read_only() { assert!(!parse("--apply --simulate").unwrap().enabled()); }
    #[test]
    fn fixture_read_only() { assert!(!parse("--net-root x --apply").unwrap().enabled()); }
    #[test]
    fn missing_path() {
        assert!(parse("--net-root").is_err());
        assert!(parse("--net-root --apply").is_err());
    }
    #[test]
    fn invalid_flag() { assert!(parse("--apply --oops").is_err()); }
    #[test]
    fn media_protocol() {
        assert_eq!(media("1\n", Duration::ZERO), Some(true));
        assert_eq!(media("0", Duration::ZERO), Some(false));
        assert_eq!(media("", Duration::ZERO), None);
        assert_eq!(media("false", Duration::ZERO), None);
    }
    #[test]
    fn stale_session_is_unknown() {
        assert_eq!(media("0", Duration::from_secs(3)), None);
    }
    #[test]
    fn dispatch_requires_apply() {
        let plan = Plan { state: State::WiredStalledFallback, action: Action::TriggerWirelessFallback };
        let mut out = Vec::new();
        execute(&parse("--apply --dry-run").unwrap(), plan, &mut out).unwrap();
        assert!(out.is_empty());
        execute(&parse("--apply").unwrap(), plan, &mut out).unwrap();
        assert_eq!(out, b"{\"request\":\"TriggerWirelessFallback\"}\n");
    }
}
