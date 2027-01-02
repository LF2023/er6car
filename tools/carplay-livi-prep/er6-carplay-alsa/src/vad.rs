//! Energy and zero-crossing gate for 16 kHz mono PCM.
pub const FRAME: usize = 320;
pub const HANGOVER: u8 = 5;

#[derive(Default)]
pub struct Vad {
    remaining: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Decision {
    pub speech: bool,
    pub dbfs: f64,
    pub zcr: f64,
}

impl Vad {
    pub fn analyze(&mut self, pcm: &[i16]) -> Result<Decision, &'static str> {
        if pcm.len() != FRAME {
            return Err("expected 320 mono samples");
        }
        let energy: i64 = pcm.iter().map(|&s| i64::from(s).pow(2)).sum();
        let crossings = pcm.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
        let zcr = crossings as f64 / (FRAME - 1) as f64;
        let power = energy as f64 / (FRAME as f64 * 32768.0 * 32768.0);
        let dbfs = 10.0 * power.max(1e-12).log10();
        let detected = dbfs >= -45.0 && (0.005..=0.40).contains(&zcr);
        let speech = detected || self.remaining > 0;
        self.remaining = if detected { HANGOVER } else { self.remaining.saturating_sub(1) };
        Ok(Decision { speech, dbfs, zcr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(amplitude: f64) -> Vec<i16> {
        (0..FRAME).map(|i| {
            (amplitude * (std::f64::consts::TAU * i as f64 / 40.0).sin()) as i16
        }).collect()
    }

    #[test]
    fn silence() {
        let d = Vad::default().analyze(&[0; FRAME]).unwrap();
        assert!(!d.speech);
        assert!((d.dbfs + 120.0).abs() < 0.001);
    }

    #[test]
    fn voiced_tone() {
        let d = Vad::default().analyze(&tone(16384.0)).unwrap();
        assert!(d.speech && (d.dbfs + 9.031).abs() < 0.01);
    }

    #[test]
    fn low_energy() {
        assert!(!Vad::default().analyze(&tone(50.0)).unwrap().speech);
    }

    #[test]
    fn reject_dc_and_nyquist() {
        let mut v = Vad::default();
        assert!(!v.analyze(&[i16::MIN; FRAME]).unwrap().speech);
        assert!(!v.analyze(&[-32000,32000].repeat(160)).unwrap().speech);
    }

    #[test]
    fn exact_hangover_and_retrigger() {
        let mut v = Vad::default();
        for count in [2, HANGOVER] {
            assert!(v.analyze(&tone(5000.0)).unwrap().speech);
            for _ in 0..count {
                assert!(v.analyze(&[0; FRAME]).unwrap().speech);
            }
        }
        assert!(!v.analyze(&[0; FRAME]).unwrap().speech);
    }

    #[test]
    fn wrong_length() {
        assert!(Vad::default().analyze(&[1; 319]).is_err());
        assert!(Vad::default().analyze(&[1; 321]).is_err());
    }
}
