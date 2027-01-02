#![forbid(unsafe_code)]

use er6_carplay_media::{
    audio::{Chunker, Pcm},
    h264::DecoderBootCache,
    touch::{map_touch, Action, TouchEvent},
};
use std::process::ExitCode;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Map(i32, i32),
    Selftest,
    Help,
    Version,
}

fn parse(args: &[&str]) -> Option<Command> {
    match args {
        ["--map-touch", x, y] => Some(Command::Map(x.parse().ok()?, y.parse().ok()?)),
        ["--selftest"] => Some(Command::Selftest),
        ["--help"] => Some(Command::Help),
        ["--version"] => Some(Command::Version),
        _ => None,
    }
}

fn audio_check() -> bool {
    let pcm = Pcm { decode_type: 48000, channels: 2 };
    let mut out = [0; 3840];
    Chunker::new(pcm, 1).and_then(|mut q| {
        q.push(&[1, 2, 3, 4])?;
        q.read_chunk(&mut out)
    }) == Ok(4) && out[..4] == [1, 2, 3, 4] && out[4..].iter().all(|&b| b == 0)
}

fn selftest() -> bool {
    let mut cache = DecoderBootCache::new();
    let p = &[0, 0, 1, 65];
    let boot = &[0, 0, 0, 1, 103, 0, 0, 0, 1, 104, 0, 0, 0, 1, 101];
    let video = cache.push(p) == Ok(None)
        && cache.push(boot) == Ok(Some(boot.to_vec()))
        && cache.push(p) == Ok(Some(p.to_vec()));
    let audio = audio_check();
    let (x_norm, y_norm) = map_touch(480, 640, None);
    let event = TouchEvent { action: Action::Down, x_norm, y_norm, flags: 0 };
    let touch = (x_norm, y_norm) == (5000, 5000)
        && TouchEvent::decode(&event.encode()) == Some(event);
    let ok = video && audio && touch;
    println!("{{\"ok\":{ok},\"h264\":{video},\"audio\":{audio},\"touch\":{touch}}}");
    ok
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).take(4).collect();
    let words: Vec<_> = args.iter().map(|s| s.to_str().unwrap_or("")).collect();
    match parse(&words) {
        Some(Command::Map(x, y)) => {
            let (x, y) = map_touch(x, y, None);
            println!("{{\"x_norm\":{x},\"y_norm\":{y}}}");
        }
        Some(Command::Help) => {
            println!("{{\"usage\":\"er6-carplay-media --map-touch <x> <y> | --selftest | --help | --version\"}}");
        }
        Some(Command::Version) => println!("{{\"version\":\"{}\"}}", env!("CARGO_PKG_VERSION")),
        Some(Command::Selftest) => {
            if !selftest() {
                return ExitCode::FAILURE;
            }
        }
        None => {
            println!("{{\"error\":\"invalid arguments\"}}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags() {
        assert_eq!(parse(&["--help"]), Some(Command::Help));
        assert_eq!(parse(&["--version"]), Some(Command::Version));
        assert_eq!(parse(&["--selftest"]), Some(Command::Selftest));
    }

    #[test]
    fn signed_coordinates() {
        assert_eq!(parse(&["--map-touch", "-1", "1280"]), Some(Command::Map(-1, 1280)));
    }

    #[test]
    fn invalid_coordinates() {
        for x in ["", "0.5", "2147483648", "abc"] {
            assert_eq!(parse(&["--map-touch", x, "1"]), None);
        }
    }

    #[test]
    fn strict_arity() {
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&["--unknown"]), None);
        assert_eq!(parse(&["--selftest", "extra"]), None);
        assert_eq!(parse(&["--map-touch", "1"]), None);
        assert_eq!(parse(&["--map-touch", "1", "2", "3"]), None);
    }

    #[test]
    fn smoke() {
        assert!(selftest());
    }
}
