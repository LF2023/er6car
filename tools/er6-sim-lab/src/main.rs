#![forbid(unsafe_code)]
#![deny(warnings)]

mod ccmp;
mod hichain;
mod rtsp_fuzz;
mod runner;

use std::fmt::Write;
use std::process::ExitCode;

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => write!(&mut out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn hex(data: &[u8]) -> String {
    let mut s = String::new();
    for b in data {
        write!(&mut s, "{b:02x}").unwrap();
    }
    quote(&s)
}

fn strings(items: Vec<String>) -> String {
    items.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",")
}

fn vectors() -> String {
    use rtsp_fuzz as rtsp;
    let frames = ccmp::VALID.iter().map(|p| hex(&p.encode().unwrap())).collect::<Vec<_>>().join(",");
    let bad = ccmp::corpus().iter().map(|v| hex(v)).collect::<Vec<_>>().join(",");
    let peers = hichain::PEERS.iter().map(|p| {
        format!(r#"{{"name":"{p:?}","mac":"{}","trusted":{}}}"#, p.mac(), *p != hichain::Peer::Phone3Sim)
    }).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            r#"{{"profile":"local-v1","peers":[{}],"ccmp":{{"order":["link","req19","reply19","req20","reply20"],"#,
            r#""link_tlv":[[1,"02"],[3,"41"],[5,"00"]],"request_tag":3,"reply_tag":4,"#,
            r#""request_uints":[[6,19,0,1],[6,20,0,1]],"reply_uints":[[0,32003,6,19,0,1],[0,32001,6,20,0,1]],"#,
            r#""hex":[{}],"invalid_hex":[{}]}},"usb":{},"response":{},"control":{},"mate30":{{"status":{},"mic":[{}]}},"#,
            r#""mate80":{{"status":{},"mic":[{}],"active_media_silence_ms":{}}},"invalid_rtsp":[{}]}}"#
        ),
        peers, frames, bad, hichain::wired_payload(), hichain::RESPONSE, quote(rtsp::CONTROL),
        quote(&rtsp::response(false, 2)), strings(rtsp::mic(false)),
        quote(&rtsp::response(true, 2)), strings(rtsp::mic(true)), rtsp::SILENCE_MS,
        strings(rtsp::corpus())
    )
}

fn selftest() -> Result<String, u8> {
    let malformed = ccmp::corpus();
    let bad_rtsp = rtsp_fuzz::corpus();
    if malformed.iter().any(|v| ccmp::Packet::decode(v).is_some())
        || bad_rtsp.iter().any(|s| rtsp_fuzz::sequence(s).is_some())
        || runner::run(runner::ROUNDS).is_err()
    {
        return Err(1);
    }
    Ok(format!(
        r#"{{"ok":true,"rounds":{},"sessions":{},"phone3_rejections":{},"invalid_ccmp":{},"invalid_rtsp":{},"virtual_silence_ms":{}}}"#,
        runner::ROUNDS, runner::ROUNDS * 3, runner::ROUNDS * 2,
        malformed.len(), bad_rtsp.len(), rtsp_fuzz::SILENCE_MS
    ))
}

fn cli(args: &[&str]) -> Result<String, u8> {
    match args {
        ["--help"] => Ok(r#"{"usage":"er6-sim-lab --selftest | --dump-vectors | --help | --version"}"#.into()),
        ["--version"] => Ok(format!(r#"{{"name":"er6-sim-lab","version":"{}"}}"#, env!("CARGO_PKG_VERSION"))),
        ["--dump-vectors"] => Ok(vectors()),
        ["--selftest"] => selftest(),
        _ => Err(2),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).take(2).collect();
    let flags: Vec<_> = args.iter().map(|arg| arg.to_str().unwrap_or("")).collect();
    match cli(&flags) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(code) => {
            let message = if code == 2 { "invalid arguments" } else { "selftest failed" };
            println!(r#"{{"ok":false,"error":"{message}"}}"#);
            ExitCode::from(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args() { assert_eq!(cli(&[]), Err(2)); }

    #[test]
    fn unknown_flag() { assert_eq!(cli(&["--remote"]), Err(2)); }

    #[test]
    fn conflicting_flags() { assert_eq!(cli(&["--help", "--version"]), Err(2)); }

    #[test]
    fn help_lists_commands() {
        let help = cli(&["--help"]).unwrap();
        for name in ["--selftest", "--dump-vectors", "--help", "--version"] {
            assert!(help.contains(name));
        }
    }

    #[test]
    fn package_version() {
        assert!(cli(&["--version"]).unwrap().contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn json_escape() {
        assert_eq!(quote("\0\r\n\\\""), r#""\u0000\r\n\\\"""#);
    }

    #[test]
    fn stable_vectors() {
        let json = cli(&["--dump-vectors"]).unwrap();
        assert_eq!(json, vectors());
        assert!(!json.contains('\n'));
        assert!(json.contains(r#""usb_connection": true"#));
        assert!(json.contains(r#""active_media_silence_ms":9000"#));
        assert!(json.contains("\\u0000"));
    }

    #[test]
    fn smoke_json() {
        let result = cli(&["--selftest"]).unwrap();
        assert!(result.contains(r#""ok":true"#));
        assert!(result.contains(r#""sessions":96"#));
    }
}
