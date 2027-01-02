use crate::wav::Wav;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Normal,
    SilentMic,
    SevereClipping,
    FrequentDropouts,
    HighDcOffset,
    LowSnr,
}

#[derive(Debug)]
pub struct Metrics {
    pub rms_dbfs: f64,
    pub peak_dbfs: f64,
    pub dc_offset: f64,
    pub clipped_samples: usize,
    pub clipping_percent: f64,
    pub noise_dbfs: f64,
    pub speech_dbfs: f64,
    pub snr_db: f64,
    pub dropouts: usize,
    pub longest_gap_ms: f64,
    pub verdict: Verdict,
}

fn level(power: f64) -> f64 {
    10.0 * (power / 32768.0_f64.powi(2)).max(1e-12).log10()
}

pub fn analyze(w: &Wav) -> Result<Metrics, &'static str> {
    let channels = w.channels as usize;
    if !matches!(channels, 1 | 2) || !matches!(w.rate, 8000 | 16000 | 44100 | 48000)
        || w.samples.is_empty() || w.samples.len() % channels != 0 {
        return Err("invalid PCM format or length");
    }
    let window = w.rate as usize / 50;
    let mut powers = Vec::new();
    let (mut total, mut sum, mut peak) = (0.0, 0.0, 0u16);
    let (mut clipped_samples, mut dropouts, mut run, mut longest) = (0, 0, 0, 0);
    for block in w.samples.chunks(window * channels) {
        let mut energy = 0.0;
        for tick in block.chunks_exact(channels) {
            if tick.iter().all(|&s| s == 0) {
                run += 1;
                if run == window {
                    dropouts += 1;
                }
                longest = longest.max(run);
            } else {
                run = 0;
            }
            for &s in tick {
                let mag = s.unsigned_abs();
                peak = peak.max(mag);
                if mag >= 32760 {
                    clipped_samples += 1;
                }
                let x = f64::from(s);
                sum += x;
                energy += x * x;
            }
        }
        total += energy;
        if block.len() == window * channels || powers.is_empty() {
            powers.push(energy / block.len() as f64);
        }
    }
    powers.sort_unstable_by(f64::total_cmp);
    let tail = powers.len() / 10;
    let noise_dbfs = level(powers[tail]);
    let speech_dbfs = level(powers[powers.len() - 1 - tail]);
    let snr_db = speech_dbfs - noise_dbfs;
    let count = w.samples.len() as f64;
    let rms_dbfs = level(total / count);
    let peak_dbfs = level(f64::from(peak).powi(2));
    let dc_offset = sum / count / 32768.0;
    let clipping_percent = 100.0 * clipped_samples as f64 / count;
    let verdict = if rms_dbfs <= -70.0 {
        Verdict::SilentMic
    } else if clipping_percent >= 1.0 {
        Verdict::SevereClipping
    } else if dropouts >= 2 {
        Verdict::FrequentDropouts
    } else if dc_offset.abs() >= 0.05 {
        Verdict::HighDcOffset
    } else if snr_db < 12.0 {
        Verdict::LowSnr
    } else {
        Verdict::Normal
    };
    Ok(Metrics {
        rms_dbfs, peak_dbfs, dc_offset, clipped_samples, clipping_percent,
        noise_dbfs, speech_dbfs, snr_db, dropouts,
        longest_gap_ms: if longest >= window { longest as f64 * 1000.0 / w.rate as f64 } else { 0.0 },
        verdict,
    })
}
