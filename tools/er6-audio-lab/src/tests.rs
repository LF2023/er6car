use crate::{echo::estimate, metrics::{analyze, Metrics, Verdict}, synth, wav::Wav};

fn mono(samples: Vec<i16>) -> Wav {
    Wav { rate: 8000, channels: 1, samples }
}

fn metrics(samples: Vec<i16>) -> Metrics {
    analyze(&mono(samples)).unwrap()
}

fn fixture() -> Vec<u8> {
    mono(vec![i16::MIN, -1, 0, i16::MAX]).encode().unwrap()
}

fn reject(offset: usize, replacement: &[u8]) {
    let mut bytes = fixture();
    bytes[offset..offset + replacement.len()].copy_from_slice(replacement);
    assert!(Wav::decode(&bytes).is_err());
}

fn resize_header(bytes: &mut [u8]) {
    let len = (bytes.len() - 8) as u32;
    bytes[4..8].copy_from_slice(&len.to_le_bytes());
}

#[test]
fn round_trip() {
    for rate in [8000, 16000, 44100, 48000] {
        for channels in [1, 2] {
            let w = Wav { rate, channels, samples: synth::noise(400, 1, 30000) };
            assert_eq!(Wav::decode(&w.encode().unwrap()).unwrap(), w);
        }
    }
}

#[test]
fn little_endian() {
    assert_eq!(&fixture()[44..], &[0, 128, 255, 255, 0, 0, 255, 127]);
}

#[test]
fn every_truncation() {
    let bytes = fixture();
    for end in 0..bytes.len() {
        assert!(Wav::decode(&bytes[..end]).is_err());
    }
}

#[test]
fn bad_container() {
    reject(0, b"RIFX");
    reject(8, b"AVI ");
    reject(4, &0u32.to_le_bytes());
}

#[test]
fn bad_codec() {
    reject(20, &[3]);
    reject(20, &[254, 255]);
}

#[test]
fn bad_bits() {
    reject(34, &[8]);
    reject(34, &[24]);
}

#[test]
fn bad_layout() {
    reject(22, &[0]);
    reject(22, &[3]);
    reject(32, &[4]);
    reject(28, &[1]);
}

#[test]
fn bad_rate() {
    reject(24, &22050u32.to_le_bytes());
    assert!(Wav { rate: 22050, ..mono(vec![1]) }.encode().is_err());
}

#[test]
fn missing_chunks() {
    reject(12, b"JUNK");
    reject(36, b"JUNK");
}

#[test]
fn overflowing_chunks() {
    reject(16, &u32::MAX.to_le_bytes());
    reject(40, &u32::MAX.to_le_bytes());
}

#[test]
fn duplicate_chunks() {
    let original = fixture();
    for chunk in [&original[12..36], &original[36..]] {
        let mut b = fixture();
        b.extend_from_slice(chunk);
        resize_header(&mut b);
        assert!(Wav::decode(&b).is_err());
    }
}

#[test]
fn odd_metadata_padding() {
    let mut b = fixture();
    b.extend_from_slice(b"JUNK\x01\0\0\0x");
    resize_header(&mut b);
    assert!(Wav::decode(&b).is_err());
    b.push(0);
    resize_header(&mut b);
    assert!(Wav::decode(&b).is_ok());
}

#[test]
fn incomplete_frames() {
    reject(40, &7u32.to_le_bytes());
    let w = Wav { channels: 2, ..mono(vec![1, 2, 3]) };
    assert!(w.encode().is_err());
    assert!(analyze(&w).is_err());
}

#[test]
fn empty_input() {
    assert!(mono(vec![]).encode().is_err());
    assert!(analyze(&mono(vec![])).is_err());
    assert!(Wav::decode(&[]).is_err());
}

#[test]
fn silence() {
    let m = metrics(vec![0; 8000]);
    assert_eq!(m.verdict, Verdict::SilentMic);
    assert_eq!(m.dropouts, 1);
    assert_eq!(m.rms_dbfs, -120.0);
    assert_eq!(m.snr_db, 0.0);
}

#[test]
fn rms_and_peak() {
    let m = metrics(synth::sine(8000, 1000, 500.0, 16384.0));
    assert!((m.rms_dbfs + 9.031).abs() < 0.002);
    assert!((m.peak_dbfs + 6.021).abs() < 0.002);
}

#[test]
fn clip_boundaries() {
    let m = metrics(vec![-32768, -32760, -32759, 32759, 32760, 32767]);
    assert_eq!(m.clipped_samples, 4);
    assert!((m.clipping_percent - 200.0 / 3.0).abs() < 1e-8);
    assert_eq!(m.peak_dbfs, 0.0);
}

#[test]
fn severe_clipping() {
    assert_eq!(metrics(synth::clipped(8000, 100)).verdict, Verdict::SevereClipping);
}

#[test]
fn signed_dc() {
    for x in [-4096, 4096] {
        let m = metrics(vec![x; 800]);
        assert_eq!(m.dc_offset, f64::from(x) / 32768.0);
        assert_eq!(m.verdict, Verdict::HighDcOffset);
    }
}

#[test]
fn gap_boundary() {
    for rate in [8000, 16000, 44100, 48000] {
        let n = rate as usize / 50;
        let mut w = Wav { rate, ..mono(vec![1; 7]) };
        w.samples.extend(vec![0; n - 1]);
        assert_eq!(analyze(&w).unwrap().dropouts, 0);
        w.samples.push(0);
        assert_eq!(analyze(&w).unwrap().dropouts, 1);
    }
}

#[test]
fn contiguous_and_trailing_gaps() {
    let m = metrics(synth::dropouts(vec![500; 1600], &[(0, 320), (320, 160), (1440, 999)]));
    assert_eq!(m.dropouts, 2);
    assert_eq!(m.longest_gap_ms, 60.0);
    assert_eq!(m.verdict, Verdict::FrequentDropouts);
}

#[test]
fn stereo_needs_both_channels() {
    let mut w = Wav { channels: 2, ..mono([0, 1].repeat(160)) };
    assert_eq!(analyze(&w).unwrap().dropouts, 0);
    w.samples.fill(0);
    assert_eq!(analyze(&w).unwrap().longest_gap_ms, 20.0);
}

#[test]
fn speech_snr() {
    let clean = metrics(synth::speech(8000, 1500, 200));
    let noisy = metrics(synth::speech(8000, 1500, 12000));
    assert_eq!(clean.verdict, Verdict::Normal);
    assert_eq!(noisy.verdict, Verdict::LowSnr);
    assert!(clean.snr_db > noisy.snr_db + 20.0);
}

#[test]
fn known_snr() {
    let mut samples = [100, -100].repeat(800);
    samples.extend([1000, -1000].repeat(800));
    assert!((metrics(samples).snr_db - 20.0).abs() < 1e-8);
}

fn lag(rate: u32, ms: u32) {
    let (a, b) = synth::echo_pair(rate, ms);
    let e = estimate(&a, &b, rate).unwrap();
    assert!((e.delay_ms - f64::from(ms)).abs() < 0.03);
    assert!((0.99..=1.0).contains(&e.strength));
}

#[test]
fn zero_delay() { lag(8000, 0); }

#[test]
fn delay_25() { lag(44100, 25); }

#[test]
fn delay_60() { lag(16000, 60); }

#[test]
fn delay_120() { lag(48000, 120); }

#[test]
fn max_delay() {
    lag(8000, 250);
    let (a, b) = synth::echo_pair(8000, 250);
    let e = estimate(&a[..2160], &b[..2160], 8000).unwrap();
    assert_eq!(e.delay_ms, 250.0);
}

#[test]
fn independent_noise() {
    let a = synth::noise(8000, 1, 20000);
    let b = synth::noise(8000, 2, 20000);
    assert!(estimate(&a, &b, 8000).unwrap().strength < 0.1);
}

#[test]
fn inverted_with_dc_and_tail() {
    let a = synth::noise(2000, 8, 10000);
    let mut b = vec![0; 80];
    b.extend(a.iter().map(|&s| 500 - s));
    let e = estimate(&a, &b, 8000).unwrap();
    assert_eq!(e.delay_ms, 10.0);
    assert!(e.strength > 0.9999);
}

#[test]
fn no_variance() {
    assert_eq!(estimate(&[0; 320], &[200; 320], 8000).unwrap().strength, 0.0);
}

#[test]
fn insufficient_echo_data() {
    assert!(estimate(&[], &[1; 160], 8000).is_err());
    assert!(estimate(&[1; 160], &[1; 159], 8000).is_err());
    assert!(estimate(&[1; 160], &[1; 160], 0).is_err());
}
