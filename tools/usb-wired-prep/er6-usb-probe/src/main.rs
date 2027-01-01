use er6_usb_probe::{
    device_node_path, is_huawei, parse_hex, parse_payload, system_devices, trigger,
    validate_trigger_target, Control, UsbDeviceInfo, USBDEVFS_CONTROL,
};
use std::process::ExitCode;

const HELP: &str = "\
er6-usb-probe [--scan]  Read-only USB inventory (default)
er6-usb-probe --trigger [--bus N --dev N] [--dry-run]
    [--req-type HEX] [--request HEX] [--value HEX] [--index HEX]
    [--payload-hex HEX] [--timeout-ms N]
Defaults: 40 34 0000 0000, empty payload, 1500 ms.
Only VID 12d1. Specify both address fields if multiple Huawei devices exist.
Payload: up to 512 bytes of contiguous hex. IN data is never printed.
--dry-run never opens usbfs. Live trigger sends one control request.
--help  --version";

#[derive(Default)]
struct Options {
    trigger: bool,
    dry_run: bool,
    bus: Option<u16>,
    dev: Option<u16>,
    control: Control,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut seen = std::collections::HashSet::new();
    let mut iter = args.iter();
    while let Some(key) = iter.next() {
        if !seen.insert(key) {
            return Err(format!("duplicate option {key}"));
        }
        let mut next = || iter.next().map(String::as_str).ok_or_else(|| format!("missing {key} argument"));
        let invalid = || format!("invalid {key} argument");
        match key.as_str() {
            "--scan" => {}
            "--trigger" => opts.trigger = true,
            "--dry-run" => opts.dry_run = true,
            "--bus" => opts.bus = Some(next()?.parse().map_err(|_| invalid())?),
            "--dev" => opts.dev = Some(next()?.parse().map_err(|_| invalid())?),
            "--req-type" => opts.control.request_type = parse_hex(next()?)?.try_into().map_err(|_| invalid())?,
            "--request" => opts.control.request = parse_hex(next()?)?.try_into().map_err(|_| invalid())?,
            "--value" => opts.control.value = parse_hex(next()?)?,
            "--index" => opts.control.index = parse_hex(next()?)?,
            "--payload-hex" => opts.control.payload = parse_payload(next()?)?,
            "--timeout-ms" => {
                opts.control.timeout_ms = next()?.parse().map_err(|_| invalid())?;
                if opts.control.timeout_ms == 0 {
                    return Err(invalid());
                }
            }
            _ => return Err("unknown option, see --help".into()),
        }
    }
    if args.iter().any(|arg| arg == "--scan") && args.len() != 1
        || !opts.trigger && !args.is_empty() && args[0] != "--scan"
    {
        return Err("use --scan alone or specify --trigger".into());
    }
    Ok(opts)
}

fn inventory(devices: &[UsbDeviceInfo]) {
    for d in devices {
        if is_huawei(d.vid) {
            println!("{} {:04x}:{:04x} {} Mbps {} {}",
                device_node_path(d.busnum, d.devnum).display(),
                d.vid, d.pid, d.speed, d.manufacturer, d.product);
            for i in &d.interfaces {
                println!("  if={:02x} class={:02x}/{:02x}/{:02x} driver={}",
                    i.number, i.class, i.subclass, i.protocol, i.driver.as_deref().unwrap_or("-"));
            }
        }
        for i in &d.interfaces {
            for name in &i.networks {
                println!("USB net {name} bus={} dev={} if={:02x}", d.busnum, d.devnum, i.number);
            }
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{HELP}");
        return Ok(());
    }
    if args == ["--version"] {
        println!("er6-usb-probe {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let mut opts = parse(&args)?;
    let devices = system_devices()?;
    if !opts.trigger {
        inventory(&devices);
        return Ok(());
    }
    let d = validate_trigger_target(&devices, opts.bus, opts.dev)?;
    let c = &mut opts.control;
    println!("{} {} {:04x}:{:04x} ioctl=0x{USBDEVFS_CONTROL:08X} bRequestType=0x{:02X} bRequest=0x{:02X} wValue=0x{:04X} wIndex=0x{:04X} wLength={} timeout={}ms",
        if opts.dry_run { "dry-run" } else { "trigger" },
        device_node_path(d.busnum, d.devnum).display(), d.vid, d.pid,
        c.request_type, c.request, c.value, c.index, c.payload.len(), c.timeout_ms);
    if !opts.dry_run {
        let n = trigger(d, c)?;
        println!("USBDEVFS_CONTROL returned {n} bytes");
        if n != c.payload.len() {
            return Err("short control transfer".into());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(line: &str) -> Result<Options, String> {
        parse(&line.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn scan_is_default_and_exclusive() {
        assert!(!options("").unwrap().trigger);
        assert!(!options("--scan").unwrap().trigger);
        for line in ["--scan --trigger", "--dry-run", "--request 34", "--trigger --trigger"] {
            assert!(options(line).is_err());
        }
    }

    #[test]
    fn dry_run_defaults() {
        let o = options("--trigger --dry-run").unwrap();
        assert!(o.trigger && o.dry_run);
        let c = o.control;
        assert_eq!((c.request_type, c.request, c.value, c.index, c.timeout_ms), (0x40, 0x34, 0, 0, 1500));
        assert!(c.payload.is_empty());
    }

    #[test]
    fn explicit_fields() {
        let o = options("--trigger --bus 2 --dev 10 --req-type c0 --request 0x01 --value abcd --index 10 --payload-hex 00ff --timeout-ms 900").unwrap();
        assert_eq!((o.bus, o.dev), (Some(2), Some(10)));
        let c = o.control;
        assert_eq!((c.request_type, c.request, c.value, c.index, c.timeout_ms), (0xc0, 1, 0xabcd, 16, 900));
        assert_eq!(c.payload, [0, 255]);
    }

    #[test]
    fn invalid_options_fail_closed() {
        for arg in ["--request 100", "--req-type ff00", "--timeout-ms 0", "--value", "--dev -1", "--unknown"] {
            assert!(options(&format!("--trigger {arg}")).is_err());
        }
    }
}
