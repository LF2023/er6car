#![forbid(unsafe_code)]

use er6_carplay_usb::device::{scan_carplay_dongles, Dongle};
use er6_carplay_usb::init::ER6;
use std::env;
use std::ffi::OsStr;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = r#"{"program":"er6-carplay-usb","options":["--scan","--plan-init","--help","--version"]}"#;

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Scan,
    PlanInit,
    Help,
    Version,
}

fn parse(args: &[impl AsRef<OsStr>]) -> Option<Action> {
    let [arg] = args else { return None };
    match arg.as_ref().to_str()? {
        "--scan" => Some(Action::Scan),
        "--plan-init" => Some(Action::PlanInit),
        "--help" => Some(Action::Help),
        "--version" => Some(Action::Version),
        _ => None,
    }
}

fn scan_json(devices: &[Dongle]) -> String {
    let entries: Vec<_> = devices.iter().map(|device| {
        format!(r#"{{"vid":"{:04x}","pid":"{:04x}"}}"#, device.vid, device.pid)
    }).collect();
    format!(r#"{{"dongles":[{}]}}"#, entries.join(","))
}

fn plan_json() -> String {
    let [open, settings] = ER6.build_init();
    let json = std::str::from_utf8(&settings.payload).expect("generated ASCII settings");
    format!(
        r#"{{"messages":[{{"name":"Open","msg_type":{},"payload_len":{}}},{{"name":"BoxSettings","msg_type":{},"payload_len":{},"payload":{}}}]}}"#,
        open.msg_type, open.payload.len(), settings.msg_type, settings.payload.len(), json
    )
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match parse(&args) {
        Some(Action::Scan) => match scan_carplay_dongles(Path::new("/sys/bus/usb/devices")) {
            Ok(devices) => println!("{}", scan_json(&devices)),
            Err(_) => {
                eprintln!(r#"{{"error":"scan_failed"}}"#);
                return ExitCode::FAILURE;
            }
        },
        Some(Action::PlanInit) => println!("{}", plan_json()),
        Some(Action::Help) => println!("{HELP}"),
        Some(Action::Version) => println!(r#"{{"version":"{}"}}"#, env!("CARGO_PKG_VERSION")),
        None => {
            eprintln!(r#"{{"error":"expected_one_option","help":"--help"}}"#);
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_four_options() {
        assert_eq!(parse(&["--scan"]), Some(Action::Scan));
        assert_eq!(parse(&["--plan-init"]), Some(Action::PlanInit));
        assert_eq!(parse(&["--help"]), Some(Action::Help));
        assert_eq!(parse(&["--version"]), Some(Action::Version));
    }

    #[test]
    fn missing_option_is_invalid() {
        let args: [&str; 0] = [];
        assert_eq!(parse(&args), None);
    }

    #[test]
    fn rejects_unknown_option() {
        assert_eq!(parse(&["--send"]), None);
        assert_eq!(parse(&["--scan=/tmp"]), None);
    }

    #[test]
    fn rejects_extra_arguments() {
        assert_eq!(parse(&["--scan", "--plan-init"]), None);
        assert_eq!(parse(&["--help", "--help"]), None);
    }

    #[test]
    fn scan_json_only_includes_ids() {
        assert_eq!(scan_json(&[]), r#"{"dongles":[]}"#);
        let dongle = Dongle { vid: 0x1314, pid: 0x1521 };
        assert_eq!(scan_json(&[dongle]), r#"{"dongles":[{"vid":"1314","pid":"1521"}]}"#);
    }

    #[test]
    fn plan_json_includes_ordered_metadata() {
        let json = plan_json();
        assert!(json.starts_with(r#"{"messages":[{"name":"Open","msg_type":1,"payload_len":28},{"name":"BoxSettings","msg_type":25,"#));
        assert!(json.contains(r#""payload":{"width":960,"height":1280,"fps":30,"#));
        assert!(json.ends_with("}}]}"));
    }
}
