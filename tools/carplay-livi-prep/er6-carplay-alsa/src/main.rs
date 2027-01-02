#![forbid(unsafe_code)]

use er6_carplay_alsa::{
    mixer::{Mixer, ATTACK, DUCK, RELEASE, UNITY},
    mixer_ctl::{snapshot_plan, Snapshot},
    resampler::Resampler,
    vad::{Vad, FRAME},
    wav::Wav,
};
use std::process::ExitCode;

const HELP: &str = r#"{"options":["--selftest","--plan-duck","--help","--version"],"optional":"--dry-run","dry_run":true}"#;
const USAGE: &str = r#"{"error":"expected one known option and at most one --dry-run"}"#;
const FAILED: &str = r#"{"ok":false,"error":"selftest failed"}"#;

fn selftest() -> Result<String, &'static str> {
    let mut playback = Resampler::new(44100, 1, 48000, 2)?;
    let mut pcm = playback.push(&[1234; 301])?;
    pcm.extend(playback.push(&[1234; 581])?);
    pcm.extend(playback.finish());
    if pcm.len() != 1920 || !pcm.iter().all(|&v| v == 1234) {
        return Err(FAILED);
    }
    let mut mic = Resampler::new(48000, 2, 16000, 1)?;
    let mut mono = mic.push(&pcm)?;
    mono.extend(mic.finish());
    if mono != [1234; FRAME] {
        return Err(FAILED);
    }
    let wav = Wav { rate: 16000, channels: 1, samples: mono };
    if Wav::decode(&wav.encode()?)? != wav {
        return Err(FAILED);
    }
    let mut mixer = Mixer::default();
    let peak = [i16::MAX; 2];
    if mixer.mix(&peak, &peak, true)? != peak {
        return Err(FAILED);
    }
    mixer.mix(&[], &vec![100; (ATTACK as usize - 1) * 2], true)?;
    if mixer.gain_q16() != DUCK {
        return Err(FAILED);
    }
    mixer.mix(&vec![0; RELEASE as usize * 2], &[], false)?;
    let mut vad = Vad::default();
    let tone: Vec<i16> = (0..FRAME).map(|i| if i % 40 < 20 { 4000 } else { -4000 }).collect();
    if mixer.gain_q16() != UNITY || vad.analyze(&[0; FRAME])?.speech
        || !vad.analyze(&tone)?.speech
    {
        return Err(FAILED);
    }
    let read = snapshot_plan();
    let fixtures = read.map(|c| {
        format!("iface=MIXER,name='{}'\n ; type=INTEGER,values=1,min=0,max=5\n : values=2",
            &c.argv[2][5..])
    });
    let saved = Snapshot::parse([&fixtures[0], &fixtures[1], &fixtures[2]])?;
    if !saved.restore_plan().iter().all(|c| c.dry_run && c.argv[3] == "2") {
        return Err(FAILED);
    }
    Ok(format!(r#"{{"ok":true,"dry_run":true,"playback_frames":{},"mic_frames":{},"duck_q16":{}}}"#,
        pcm.len() / 2, wav.samples.len(), DUCK))
}

fn plan() -> String {
    // All argv strings here are fixed ASCII literals without JSON metacharacters.
    let reads = snapshot_plan().iter().map(|c| {
        format!(r#"["{}"]"#, c.argv.join(r#"",""#))
    }).collect::<Vec<_>>().join(",");
    format!(r#"{{"dry_run":true,"rate":48000,"duck_db":-12,"attack_frames":{},"release_frames":{},"snapshot":[{}],"restore":"cset saved values on exit"}}"#,
        ATTACK, RELEASE, reads)
}

fn run(args: &[&str]) -> Result<String, (u8, &'static str)> {
    let option = match args {
        [arg] | ["--dry-run", arg] | [arg, "--dry-run"] => *arg,
        _ => return Err((2, USAGE)),
    };
    match option {
        "--help" => Ok(HELP.to_owned()),
        "--version" => Ok(format!(r#"{{"version":"{}"}}"#, env!("CARGO_PKG_VERSION"))),
        "--plan-duck" => Ok(plan()),
        "--selftest" => selftest().map_err(|_| (1, FAILED)),
        _ => Err((2, USAGE)),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let options: Vec<_> = args.iter().map(|s| s.to_str().unwrap_or("")).collect();
    match run(&options) {
        Ok(json) => {
            println!("{}", json);
            ExitCode::SUCCESS
        }
        Err((code, json)) => {
            println!("{}", json);
            ExitCode::from(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selftest_json() {
        assert_eq!(run(&["--selftest"]).unwrap(),
            r#"{"ok":true,"dry_run":true,"playback_frames":960,"mic_frames":320,"duck_q16":16462}"#);
    }

    #[test]
    fn help_and_version() {
        assert_eq!(run(&["--help"]).unwrap(), HELP);
        assert_eq!(run(&["--version"]).unwrap(), r#"{"version":"0.1.0"}"#);
    }

    #[test]
    fn plan_defaults_to_dry_run() {
        let plan = run(&["--plan-duck"]).unwrap();
        assert_eq!(plan, run(&["--dry-run", "--plan-duck"]).unwrap());
        assert_eq!(plan, run(&["--plan-duck", "--dry-run"]).unwrap());
        assert!(plan.contains(r#"["amixer","cget","name=Asp Primary-Balance"]"#));
        assert_eq!(plan.matches("cget").count(), 3);
    }

    #[test]
    fn missing_or_unknown() {
        assert_eq!(run(&[]), Err((2, USAGE)));
        assert_eq!(run(&["--apply"]), Err((2, USAGE)));
        assert_eq!(run(&["--dry-run"]), Err((2, USAGE)));
    }

    #[test]
    fn conflicting_or_extra() {
        assert!(run(&["--version", "--help"]).is_err());
        assert!(run(&["--plan-duck", "--dry-run", "--dry-run"]).is_err());
        assert!(run(&["--dry-run", "--dry-run"]).is_err());
    }
}
