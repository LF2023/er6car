#![forbid(unsafe_code)]

use er6_carplay_display::compositor::{blit, Filter, Rect, CANVAS_BYTES, HEIGHT, WIDTH};
use er6_carplay_display::evdev::{self, Calibration, Decoder, Phase};
use er6_carplay_display::yuv::{convert, Format, Matrix};
use er6_carplay_display::Error;
use std::ffi::OsStr;
use std::process::ExitCode;

fn layout() -> Result<String, Error> {
    let safe = Rect::default();
    let (x, y, w, h) = safe.xywh();
    let (dx, dy, dw, dh) = safe.fit(1280, 720)?.xywh();
    Ok(format!(
        r#"{{"screen":[{},{}],"safe_xywh":[{},{},{},{}],"source":[1280,720],"dst_xywh":[{},{},{},{}]}}"#,
        WIDTH, HEIGHT, x, y, w, h, dx, dy, dw, dh
    ))
}

fn selftest() -> Result<bool, Error> {
    let mut frame = [0; 16];
    let mut canvas = vec![17; CANVAS_BYTES];
    let safe = Rect::default();
    for (format, matrix, yuv) in [
        (Format::Nv12, Matrix::Bt601, [81, 81, 81, 81, 90, 240]),
        (Format::Yuv420p, Matrix::Bt709, [63, 63, 63, 63, 102, 240]),
    ] {
        convert(2, 2, format, matrix, &yuv, &mut frame)?;
        if !frame.chunks_exact(4).all(|p| p[0] <= 2 && p[1] <= 2 && p[2] >= 253 && p[3] == 255) {
            return Ok(false);
        }
        for mode in [Filter::Nearest, Filter::Bilinear] {
            canvas.fill(17);
            let target = blit(&frame, 2, 2, &mut canvas, safe, mode)?;
            let offset = 140 * WIDTH * 4;
            if target.xywh() != (0, 140, 960, 960)
                || canvas[offset..offset + 4] != frame[..4]
                || canvas[80 * WIDTH * 4..80 * WIDTH * 4 + 4] != [0, 0, 0, 255]
                || canvas[0] != 17 || canvas[CANVAS_BYTES - 1] != 17
            {
                return Ok(false);
            }
        }
    }
    let mut decoder = Decoder::new(Calibration::new((0, 959), (0, 1279), safe.fit(1280, 720)?)?);
    let mut events = Vec::new();
    for (kind, code, value) in [
        (evdev::EV_ABS, evdev::ABS_MT_TRACKING_ID, 7_i32),
        (evdev::EV_ABS, evdev::ABS_MT_POSITION_X, 959),
        (evdev::EV_ABS, evdev::ABS_MT_POSITION_Y, 889),
        (evdev::EV_SYN, evdev::SYN_REPORT, 0),
        (evdev::EV_ABS, evdev::ABS_MT_POSITION_Y, 1200),
        (evdev::EV_SYN, evdev::SYN_REPORT, 0),
    ] {
        let mut raw = [0; 16];
        raw[8..10].copy_from_slice(&kind.to_le_bytes());
        raw[10..12].copy_from_slice(&code.to_le_bytes());
        raw[12..].copy_from_slice(&value.to_le_bytes());
        for chunk in raw.chunks(5) {
            decoder.feed(chunk, |t| events.push(t))?;
        }
    }
    decoder.finish()?;
    Ok(events.len() == 2 && events[0].phase == Phase::Down
        && (events[0].x, events[0].y) == (10000, 10000) && events[1].phase == Phase::Up)
}

fn run(args: &[impl AsRef<OsStr>]) -> (u8, String) {
    let flag = match args {
        [one] => one.as_ref().to_str(),
        _ => None,
    };
    match flag {
        Some("--help") => (0, r#"{"options":["--selftest","--layout","--help","--version"]}"#.into()),
        Some("--version") => (0, format!(
            r#"{{"name":"{}","version":"{}"}}"#, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")
        )),
        Some("--layout") => match layout() {
            Ok(json) => (0, json),
            Err(_) => (1, r#"{"error":"layout"}"#.into()),
        },
        Some("--selftest") => {
            let ok = selftest() == Ok(true);
            (u8::from(!ok), format!(r#"{{"selftest":{}}}"#, ok))
        }
        _ => (2, r#"{"error":"expected exactly one supported option"}"#.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (status, json) = run(&args);
    println!("{}", json);
    ExitCode::from(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_flag() {
        assert_eq!(run(&[] as &[&str]).0, 2);
    }

    #[test]
    fn unknown_flag() {
        assert_eq!(run(&["--test"]).0, 2);
    }

    #[test]
    fn multiple_flags() {
        assert_eq!(run(&["--layout", "--help"]).0, 2);
    }

    #[test]
    fn positional_rejected() {
        assert_eq!(run(&["layout"]).0, 2);
    }

    #[test]
    fn help_lists_options() {
        assert_eq!(run(&["--help"]), (0, r#"{"options":["--selftest","--layout","--help","--version"]}"#.into()));
    }

    #[test]
    fn version_json() {
        assert_eq!(run(&["--version"]), (0, r#"{"name":"er6-carplay-display","version":"0.1.0"}"#.into()));
    }

    #[test]
    fn layout_json() {
        assert_eq!(run(&["--layout"]), (0, r#"{"screen":[960,1280],"safe_xywh":[0,80,960,1080],"source":[1280,720],"dst_xywh":[0,350,960,540]}"#.into()));
    }

    #[test]
    fn selftest_json() {
        assert_eq!(run(&["--selftest"]), (0, r#"{"selftest":true}"#.into()));
    }
}
