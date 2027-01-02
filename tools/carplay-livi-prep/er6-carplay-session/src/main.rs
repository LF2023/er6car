#![forbid(unsafe_code)]

use er6_carplay_session::{
    audio::{Router, Source, SAMPLE_RATE},
    geometry::{Mode, Viewport},
    keys::{Action, Mapper, DEFAULT_CODES},
    session::{Error, Event, ExternalProjectionLock, Projection, Session},
};
use std::{env, process::ExitCode};

fn simulate() -> Result<String, &'static str> {
    use Event::*;
    let lock = ExternalProjectionLock::default();
    let mut session = Session::new(lock.clone());
    let hicar = lock.claim_hicar().map_err(|_| "lease_failed")?;
    session.step(Attach, 0).map_err(|_| "attach_failed")?;
    if session.step(Negotiate, 1) != Err(Error::Busy(Projection::HiCar)) {
        return Err("arbitration_failed");
    }
    drop(hicar);
    let mut states = String::from(r#""Idle","DongleAttached""#);
    for (event, ms) in [
        (Negotiate, 2), (Ready, 3), (Pause, 4), (Resume, 5), (Fault, 6),
        (Retry, 506), (Negotiate, 507), (Ready, 508), (Detach, 509),
    ] {
        let state = session.step(event, ms).map_err(|_| "transition_failed")?;
        states.push_str(&format!(",\"{state:?}\""));
    }
    let mut audio = Router::new(4);
    audio.set_active(Source::Media, true);
    audio.set_active(Source::Navigation, true);
    let input = [[10000; 2], [0; 2], [42; 2], [0; 2]];
    for _ in 0..4 {
        audio.mix_frame(input);
    }
    let gain = audio.media_gain();
    audio.set_active(Source::PhoneCall, true);
    let call = audio.mix_frame(input) == input[2];
    let mut keys = Mapper::new(DEFAULT_CODES, 80);
    let debounced = keys.press(164, 0) == Some(Action::Consumer(0xcd))
        && keys.press(164, 1).is_none();
    if lock.owner().is_some() || gain != 3000 || !call || !debounced {
        return Err("simulation_failed");
    }
    Ok(format!(
        r#"{{"states":[{states}],"hicar_blocked":true,"released":true,"sample_rate":{SAMPLE_RATE},"media_gain_bp":{gain},"call_preempted":{call},"debounced":{debounced}}}"#
    ))
}

fn run(args: &[String]) -> Result<String, &'static str> {
    match args {
        [flag] if flag == "--simulate-session" => simulate(),
        [flag, w, h, x, y] if flag == "--map-touch" => {
            let view = Viewport::new(
                w.parse().map_err(|_| "invalid_width")?,
                h.parse().map_err(|_| "invalid_height")?,
                Mode::Letterbox,
            ).map_err(|_| "zero_dimension")?;
            let (u, v) = view.normalize(
                x.parse().map_err(|_| "invalid_x")?,
                y.parse().map_err(|_| "invalid_y")?,
            );
            let (px, py) = view.pixel(u, v).map_err(|_| "invalid_point")?;
            let r = view.rect();
            Ok(format!(
                r#"{{"viewport":[{},{},{},{}],"normalized":[{u:.9},{v:.9}],"pixel":[{px},{py}]}}"#,
                r.x, r.y, r.width, r.height
            ))
        }
        [flag] if flag == "--version" => Ok(format!(
            r#"{{"name":"{}","version":"{}"}}"#,
            env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")
        )),
        [flag] if flag == "--help" => Ok(String::from(
            r#"{"usage":"er6-carplay-session --simulate-session | --map-touch W H X Y | --help | --version"}"#,
        )),
        _ => Err("invalid_arguments"),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1)
        .map(|s| s.to_string_lossy().into_owned()).collect();
    match run(&args) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(r#"{{"error":"{error}"}}"#);
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(line: &str) -> Result<String, &'static str> {
        run(&line.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn stable_smoke_output() {
        let result = cli("--simulate-session").unwrap();
        assert_eq!(result, cli("--simulate-session").unwrap());
        assert!(result.contains(r#""FaultCooldown","DongleAttached""#));
        assert!(result.contains(r#""hicar_blocked":true"#));
    }

    #[test]
    fn landscape_json() {
        assert_eq!(
            cli("--map-touch 1280 720 -10 2000").unwrap(),
            r#"{"viewport":[0,370,960,540],"normalized":[0.000000000,1.000000000],"pixel":[0,909]}"#
        );
    }

    #[test]
    fn rejects_malformed_input() {
        for line in ["", "--unknown", "--map-touch 1", "--map-touch 0 1 2 3",
                     "--map-touch 1 1 NaN 3", "--version extra"] {
            assert!(cli(line).is_err());
        }
    }

    #[test]
    fn metadata_flags() {
        assert!(cli("--help").unwrap().contains("--map-touch W H X Y"));
        assert!(cli("--version").unwrap().contains(env!("CARGO_PKG_VERSION")));
    }
}
