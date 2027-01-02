//! Durations are in milliseconds and amplitudes in PCM counts.
use std::f64::consts::TAU;

fn ticks(rate: u32, ms: u32) -> usize {
    (u64::from(rate) * u64::from(ms) / 1000) as usize
}

pub fn sine(rate: u32, ms: u32, hz: f64, amplitude: f64) -> Vec<i16> {
    (0..ticks(rate, ms)).map(|i| {
        (amplitude * (TAU * hz * i as f64 / rate as f64).sin()).round() as i16
    }).collect()
}

pub fn clipped(rate: u32, ms: u32) -> Vec<i16> {
    sine(rate, ms, 400.0, 55000.0)
}

pub fn noise(n: usize, mut seed: u32, amplitude: u16) -> Vec<i16> {
    (0..n).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (((seed >> 16) as i32 - 32768) * i32::from(amplitude.min(32767)) / 32768) as i16
    }).collect()
}

pub fn speech(rate: u32, ms: u32, background: u16) -> Vec<i16> {
    let mut track = noise(ticks(rate, ms), 42, background);
    for (i, s) in track.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let phase = t % 0.5;
        if phase < 0.32 {
            let env = (std::f64::consts::PI * phase / 0.32).sin();
            let voice = (TAU * 173.0 * t).sin() + 0.4 * (TAU * 346.0 * t).sin();
            *s = s.saturating_add((12000.0 * env * voice).round() as i16);
        }
    }
    track
}

/// Gaps are (start, length) in mono samples.
pub fn dropouts(mut track: Vec<i16>, gaps: &[(usize, usize)]) -> Vec<i16> {
    for &(start, len) in gaps {
        if let Some(tail) = track.get_mut(start..) {
            let end = len.min(tail.len());
            tail[..end].fill(0);
        }
    }
    track
}

pub fn echo_pair(rate: u32, delay_ms: u32) -> (Vec<i16>, Vec<i16>) {
    let src = noise(rate as usize, 17, 18000);
    let mut mic = noise(src.len(), 91, 80);
    for (out, &s) in mic.iter_mut().skip(ticks(rate, delay_ms)).zip(&src) {
        *out += s / 2;
    }
    (src, mic)
}
