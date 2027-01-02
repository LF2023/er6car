#![forbid(unsafe_code)]

use er6_audio_lab::{echo, metrics::{analyze, Verdict}, synth, wav::Wav};
use std::{env, ffi::{OsStr, OsString}, fs, process::ExitCode};

const HELP: &str = r#"{"usage":"er6-audio-lab --analyze <wav> | --echo <ref.wav> <mic.wav> | --selftest | --help | --version"}"#;

fn selftest() -> Result<String, &'static str> {
    let rate = 8000;
    let gaps = synth::dropouts(synth::speech(rate, 1000, 200), &[(100, 160), (4000, 320)]);
    let cases = [
        (vec![0; 800], Verdict::SilentMic),
        (synth::clipped(rate, 200), Verdict::SevereClipping),
        (gaps, Verdict::FrequentDropouts),
        (vec![4096; 800], Verdict::HighDcOffset),
        (synth::speech(rate, 1000, 200), Verdict::Normal),
        (synth::speech(rate, 1000, 12000), Verdict::LowSnr),
    ];
    for (samples, expected) in cases {
        let w = Wav { rate, channels: 1, samples };
        let bytes = w.encode().map_err(|_| "encode failed")?;
        let decoded = Wav::decode(&bytes).map_err(|_| "decode failed")?;
        if decoded != w || analyze(&decoded)?.verdict != expected {
            return Err("metrics selftest failed");
        }
    }
    let (a, b) = synth::echo_pair(rate, 60);
    let e = echo::estimate(&a, &b, rate)?;
    if (e.delay_ms - 60.0).abs() > 0.01 || e.strength < 0.99 {
        return Err("echo selftest failed");
    }
    Ok(r#"{"selftest":"ok","verdicts":6,"echo_delay_ms":60}"#.into())
}

fn run(args: &[OsString], read: impl Fn(&OsStr) -> Result<Wav, &'static str>)
    -> Result<String, &'static str>
{
    match args {
        [op] if op == "--help" => Ok(HELP.into()),
        [op] if op == "--version" => Ok(format!(
            r#"{{"version":"{}"}}"#, env!("CARGO_PKG_VERSION"))),
        [op] if op == "--selftest" => selftest(),
        [op, path] if op == "--analyze" => {
            let w = read(path)?;
            let m = analyze(&w)?;
            Ok(format!(concat!(
                "{{\"sample_rate\":{},\"channels\":{},\"samples\":{},",
                "\"rms_dbfs\":{:.3},\"peak_dbfs\":{:.3},\"dc_offset\":{:.6},",
                "\"clipped_samples\":{},\"clipping_percent\":{:.6},",
                "\"noise_dbfs\":{:.3},\"speech_dbfs\":{:.3},\"snr_db\":{:.3},",
                "\"dropouts\":{},\"longest_gap_ms\":{:.3},\"verdict\":\"{:?}\"}}"
            ), w.rate, w.channels, w.samples.len(), m.rms_dbfs, m.peak_dbfs,
                m.dc_offset, m.clipped_samples, m.clipping_percent, m.noise_dbfs,
                m.speech_dbfs, m.snr_db, m.dropouts, m.longest_gap_ms, m.verdict))
        }
        [op, reference, mic] if op == "--echo" => {
            let a = read(reference)?;
            let b = read(mic)?;
            if a.rate != b.rate || a.channels != 1 || b.channels != 1 {
                return Err("echo requires equal-rate mono WAVs");
            }
            let e = echo::estimate(&a.samples, &b.samples, a.rate)?;
            Ok(format!(r#"{{"delay_ms":{:.3},"strength":{:.6},"detected":{}}}"#,
                e.delay_ms, e.strength, e.strength >= 0.3))
        }
        _ => Err("invalid arguments, see --help"),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match run(&args, |path| {
        let bytes = fs::read(path).map_err(|_| "cannot read WAV")?;
        Wav::decode(&bytes).map_err(|_| "invalid or unsupported PCM WAV")
    }) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!(r#"{{"error":"{msg}"}}"#);
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod cli_tests;
