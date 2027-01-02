mod hwnearby;
mod sha256;
mod supervisor;
mod sysfs;
mod usbfs;

use hwnearby::{model_id, valid_name, Packet, IP};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use supervisor::{log_port, parse_port, Action, HotplugSupervisor};
use sysfs::Phone;
use usbfs::Failure;

const HELP: &str = "\
er6-usb-wired-ctl [--once | --watch [--interval-ms N]] [--dry-run | --apply]
  --once                 one scan (default)
  --watch                poll until SIGINT/SIGTERM
  --interval-ms N        100..60000 (default 1000)
  --ncm-wait-secs N      1..3600 (default 15)
  --dry-run              plan only (default)
  --apply                enable Linux USB and network changes
  --model-id HEX         8 hex digits (default 00041400)
  --bt-mac-file PATH     /sys/class/bluetooth/hci0/address
  --hellocar-log PATH    /data/hellocar/logs/hellocar.log
  --port N               override log discovery (fallback 4005)
  --ip 192.168.66.100    fixed ER6 address
  --name NAME            default ER6Car
  --help | --version";

struct Options {
    watch: bool,
    apply: bool,
    interval: Duration,
    wait: u64,
    model: [u8; 4],
    mac_file: PathBuf,
    log: PathBuf,
    port: Option<u16>,
    name: String,
}

fn parse(args: &[String]) -> Option<Options> {
    let mut opts = Options {
        watch: false, apply: false,
        interval: Duration::from_secs(1), wait: 15,
        model: [0, 4, 0x14, 0],
        mac_file: "/sys/class/bluetooth/hci0/address".into(),
        log: "/data/hellocar/logs/hellocar.log".into(),
        port: None, name: "ER6Car".into(),
    };
    let mut seen = HashSet::new();
    let mut iter = args.iter().map(String::as_str);
    while let Some(key) = iter.next() {
        if !seen.insert(key) {
            return None;
        }
        let mut value = || iter.next().filter(|s| !s.is_empty() && !s.starts_with('-'));
        match key {
            "--watch" => opts.watch = true,
            "--once" | "--dry-run" => (),
            "--apply" => opts.apply = true,
            "--interval-ms" => {
                let n = parse_port(value()?)?;
                if !(100..=60000).contains(&n) {
                    return None;
                }
                opts.interval = Duration::from_millis(n.into());
            }
            "--ncm-wait-secs" => {
                opts.wait = parse_port(value()?)?.into();
                if opts.wait > 3600 {
                    return None;
                }
            }
            "--model-id" => opts.model = model_id(value()?)?,
            "--bt-mac-file" => opts.mac_file = value()?.into(),
            "--hellocar-log" => opts.log = value()?.into(),
            "--port" => opts.port = Some(parse_port(value()?)?),
            "--ip" if value()? == IP => (),
            "--name" => opts.name = value()?.into(),
            _ => return None,
        }
    }
    if (opts.apply && seen.contains("--dry-run")) || (opts.watch && seen.contains("--once"))
        || (!opts.watch && seen.contains("--interval-ms")) || !valid_name(&opts.name) {
        return None;
    }
    Some(opts)
}

static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "linux")]
fn install_signals() -> bool {
    use std::os::raw::c_int;
    extern "C" fn stop(_: c_int) {
        STOP.store(true, Ordering::Relaxed);
    }
    extern "C" {
        fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
    }
    // SAFETY: Linux signal handlers have this C ABI. The static handler only
    // stores a lock-free flag. SIG_ERR is the all-ones pointer on Linux.
    unsafe { signal(2, stop) != usize::MAX && signal(15, stop) != usize::MAX }
}

#[cfg(not(target_os = "linux"))]
fn install_signals() -> bool {
    false
}

fn current(p: &Phone) -> bool {
    sysfs::scan(Path::new("/sys")).map(|v| v.contains(p)).unwrap_or(false)
}

fn packet(o: &Options, port: u16) -> Option<Packet> {
    let mut text = String::new();
    File::open(&o.mac_file).ok()?.take(64).read_to_string(&mut text).ok()?;
    Packet::build(o.model, &text, &o.name, port)
}

fn configure(p: &Phone, iface: &str, ip: &str, mask: &str) -> bool {
    if !cfg!(target_os = "linux") || !p.eligible() || !p.ncm || !sysfs::safe_iface(iface)
        || p.iface.as_deref() != Some(iface) || ip != IP || mask != hwnearby::MASK {
        return false;
    }
    let paths = ["/sbin/ifconfig", "/usr/sbin/ifconfig", "/bin/ifconfig", "/usr/bin/ifconfig"];
    let Some(bin) = paths.iter().find(|path| Path::new(path).is_file()) else {
        return false;
    };
    if !current(p) || STOP.load(Ordering::Relaxed) {
        return false;
    }
    Command::new(bin).args([iface, ip, "netmask", mask, "up"])
        .env_clear().stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .status().map(|status| status.success()).unwrap_or(false)
}

fn event(line: &str) -> bool {
    writeln!(io::stdout().lock(), "{line}").is_ok()
}

fn cycle(o: &Options, s: &mut HotplugSupervisor, start: Instant) -> bool {
    let Ok(phones) = sysfs::scan(Path::new("/sys")) else {
        event(r#"{"event":"scan_failed"}"#);
        return false;
    };
    let mut success = true;
    let actions = s.poll(&phones, start.elapsed());
    if actions.is_empty() && !o.watch {
        return event(&format!(r#"{{"event":"idle","phones":{}}}"#, phones.len()));
    }
    for (p, action) in actions {
        if STOP.load(Ordering::Relaxed) {
            break;
        }
        let mut status = if o.apply { "ok" } else { "dry_run" };
        let details = match &action {
            Action::SendHwNearby { bus, dev } => {
                let port = o.port.or_else(|| log_port(&o.log)).unwrap_or(4005);
                if o.apply {
                    let result = packet(o, port)
                        .filter(|_| current(&p) && !STOP.load(Ordering::Relaxed))
                        .ok_or(Failure::BeforeTransfer)
                        .and_then(|pkt| usbfs::send(&p, &pkt));
                    match result {
                        Ok(()) => (),
                        Err(Failure::BeforeTransfer) => {
                            s.retry(&p, &action, start.elapsed());
                            status = "preflight_failed";
                            success = false;
                        }
                        Err(Failure::TransferAttempted) => {
                            status = "transfer_uncertain";
                            success = false;
                        }
                    }
                }
                let len = 93 + o.name.len();
                format!(r#""event":"send_hwnearby","bus":{bus},"dev":{dev},"port":{port},"bytes":{len},"ip":"{IP}""#)
            }
            Action::ConfigureNet { iface, ip, netmask } => {
                if o.apply && !configure(&p, iface, ip, netmask) {
                    s.retry(&p, &action, start.elapsed());
                    status = "configure_failed";
                    success = false;
                }
                format!(r#""event":"configure_net","iface":"{iface}","ip":"{ip}","netmask":"{netmask}","up":true"#)
            }
            Action::WaitExpired => {
                status = "timeout";
                format!(r#""event":"ncm_wait","bus":{},"dev":{}"#, p.bus, p.dev)
            }
        };
        if !event(&format!(r#"{{{details},"status":"{status}"}}"#)) {
            STOP.store(true, Ordering::Relaxed);
            return false;
        }
    }
    success
}

fn main() -> ExitCode {
    let Some(args) = std::env::args_os().skip(1).map(|a| a.into_string().ok()).collect::<Option<Vec<_>>>() else {
        return ExitCode::from(2);
    };
    if args.len() == 1 {
        match args[0].as_str() {
            "--help" => { println!("{HELP}"); return ExitCode::SUCCESS; }
            "--version" => {
                println!("er6-usb-wired-ctl {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            _ => (),
        }
    }
    let Some(o) = parse(&args) else {
        eprintln!("Invalid arguments. See --help.");
        return ExitCode::from(2);
    };
    if (o.apply && !cfg!(target_os = "linux")) || (o.watch && !install_signals()) {
        eprintln!("Linux runtime required or signal setup failed.");
        return ExitCode::FAILURE;
    }
    let mut s = HotplugSupervisor::new(o.wait);
    let start = Instant::now();
    while !STOP.load(Ordering::Relaxed) {
        let ok = cycle(&o, &mut s, start);
        if !o.watch {
            return if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        }
        let until = Instant::now() + o.interval;
        while !STOP.load(Ordering::Relaxed) && Instant::now() < until {
            std::thread::sleep(until.saturating_duration_since(Instant::now()).min(Duration::from_millis(100)));
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(s: &str) -> Option<Options> {
        parse(&s.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }

    #[test]
    fn safe_defaults() {
        let o = cli("").unwrap();
        assert!(!o.apply && !o.watch);
        assert_eq!(o.wait, 15);
        assert_eq!(o.interval, Duration::from_secs(1));
        assert_eq!(o.model, model_id("00041400").unwrap());
        assert_eq!(o.port, None);
        assert!(!cli("--dry-run --once").unwrap().apply);
    }

    #[test]
    fn explicit_apply() {
        let o = cli("--watch --apply --interval-ms 250 --port 4123 --model-id 1234ABcd --name ER6").unwrap();
        assert!(o.apply && o.watch);
        assert_eq!(o.port, Some(4123));
        assert_eq!(o.interval, Duration::from_millis(250));
        assert_eq!(o.model, [0x12, 0x34, 0xab, 0xcd]);
    }

    #[test]
    fn conflicts() {
        for args in ["--dry-run --apply", "--apply --dry-run", "--once --watch",
                     "--apply --apply", "--apply --help", "--port 12 --port 13"] {
            assert!(cli(args).is_none());
        }
    }

    #[test]
    fn invalid_values() {
        for args in ["--apply --unknown", "--port 0", "--port +1", "--port 65536",
                     "--model-id 0000", "--model-id 00x41400", "--ip 192.168.66.101",
                     "--bt-mac-file --apply", "--hellocar-log", "--name", "--interval-ms 1000",
                     "--watch --interval-ms 0", "--ncm-wait-secs 0"] {
            assert!(cli(args).is_none());
        }
    }

    #[test]
    fn paths_and_address() {
        let o = cli("--bt-mac-file /foo --hellocar-log /bar --ip 192.168.66.100").unwrap();
        assert_eq!(o.mac_file, Path::new("/foo"));
        assert_eq!(o.log, Path::new("/bar"));
    }
}
