#![forbid(unsafe_code)]

use er6_usb_ncm_daemon::{poll_wired_net, UsbSwitchSequence};
use std::{env, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let flag = args.next();
    match flag.as_deref().and_then(|s| s.to_str()) {
        Some("--help") if args.len() == 0 => {
            println!("er6-usb-ncm-daemon --check-once | --plan-aoa [STRING ...] | --version | --help");
            println!("Read-only sysfs poll or offline Huawei AOA preview (0-6 UTF-8 strings).");
        }
        Some("--version") if args.len() == 0 => {
            println!("er6-usb-ncm-daemon {}", env!("CARGO_PKG_VERSION"));
        }
        Some("--check-once") if args.len() == 0 => match poll_wired_net(Path::new("/sys")) {
            Ok(nets) => {
                let rows: Vec<_> = nets.iter().map(|net| net.status_json()).collect();
                println!(r#"{{"interfaces":[{}]}}"#, rows.join(","));
            }
            Err(_) => {
                println!(r#"{{"error":"sysfs_unavailable"}}"#);
                return ExitCode::FAILURE;
            }
        },
        Some("--plan-aoa") => {
            let strings: Result<Vec<_>, _> = args.map(|arg| arg.into_string()).collect();
            let Ok(strings) = strings else {
                eprintln!("Expected UTF-8 strings");
                return ExitCode::from(2);
            };
            let strings: Vec<_> = strings.iter().map(String::as_str).collect();
            let plan = UsbSwitchSequence::new(0x12d1, "preview", None, &strings);
            let plan = match plan {
                Ok(plan) => plan,
                Err(err) => {
                    eprintln!("Invalid AOA plan: {err:?}");
                    return ExitCode::from(2);
                }
            };
            println!("Offline preview VID=0x12d1");
            for step in plan.preview() {
                let label = match step.request {
                    0x33 => "GET_PROTOCOL",
                    0x34 => "SEND_STRING",
                    _ => "ACCESSORY_START",
                };
                println!(
                    "{label} bmRequestType=0x{:02X} bRequest=0x{:02X} wValue={} wIndex={} wLength={} OUT={:02X?}",
                    step.request_type, step.request, step.value, step.index, step.length, step.payload
                );
                if step.request == 0x33 {
                    println!("Continue only if exactly 2 bytes returned and LE16 >= 1");
                }
            }
        }
        _ => {
            eprintln!("Use --help for usage");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
