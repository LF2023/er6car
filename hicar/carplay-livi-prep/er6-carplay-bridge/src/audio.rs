//! One call per 20 ms of synchronized 48 kHz stereo S16_LE.
pub const SAMPLE_RATE: usize = 48_000;
pub const BLOCK_SAMPLES: usize = SAMPLE_RATE / 50; // per channel
pub const BLOCK_BYTES: usize = BLOCK_SAMPLES * 4;
pub const HOLD_BLOCKS: u8 = 5;
const DUCK: f32 = 0.30;
const RELEASE_STEP: f32 = (1.0 - DUCK) / 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamRole {
    MainMedia,
    AltNav,
    VoiceCall,
    Siri,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixError {
    Misaligned,
    WrongBlockSize,
    DuplicateRole,
}

fn validate(len: usize) -> Result<(), MixError> {
    if len % 4 != 0 {
        Err(MixError::Misaligned)
    } else if len != BLOCK_BYTES {
        Err(MixError::WrongBlockSize)
    } else {
        Ok(())
    }
}

// Unit slope at the knee, asymptotic to full scale, symmetric about zero.
fn limit(sample: f32) -> i16 {
    let excess = sample.abs() - 28_000.0;
    let value = if excess > 0.0 {
        (28_000.0 + 4767.0 * excess / (4767.0 + excess)).copysign(sample)
    } else {
        sample
    };
    value.round() as i16
}

#[derive(Debug)]
pub struct CarPlayMixer {
    gain: f32,
    hold: u8,
}

impl Default for CarPlayMixer {
    fn default() -> Self {
        Self { gain: 1.0, hold: 0 }
    }
}

impl CarPlayMixer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Omit inactive roles. Presence of AltNav or Siri signals active speech,
    /// including pauses. Invalid blocks leave both state and output untouched.
    pub fn mix_block(
        &mut self,
        inputs: &[(StreamRole, &[u8])],
        output: &mut [u8],
    ) -> Result<(), MixError> {
        use StreamRole::*;
        validate(output.len())?;
        let mut tracks = [None; 4];
        for &(role, data) in inputs {
            validate(data.len())?;
            if tracks[role as usize].replace(data).is_some() {
                return Err(MixError::DuplicateRole);
            }
        }
        let active = tracks[AltNav as usize].is_some() || tracks[Siri as usize].is_some();
        let end = if active {
            self.hold = HOLD_BLOCKS;
            DUCK
        } else if self.hold > 0 {
            self.hold -= 1;
            DUCK
        } else {
            (self.gain + RELEASE_STEP).min(1.0)
        };
        for (i, pair) in output.chunks_exact_mut(4).enumerate() {
            let t = (i + 1) as f32 / BLOCK_SAMPLES as f32;
            let gain = self.gain + (end - self.gain) * t;
            for ch in [0, 2] {
                let offset = i * 4 + ch;
                let mut sum = 0.0;
                for (role, data) in tracks.iter().enumerate() {
                    if let Some(bytes) = data {
                        let pcm = i16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
                        sum += f32::from(pcm) * if role == MainMedia as usize { gain } else { 1.0 };
                    }
                }
                pair[ch..ch + 2].copy_from_slice(&limit(sum).to_le_bytes());
            }
        }
        self.gain = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{StreamRole::*, *};

    fn tone(value: i16) -> Vec<u8> {
        value.to_le_bytes().repeat(BLOCK_SAMPLES * 2)
    }

    fn left(data: &[u8], index: usize) -> i16 {
        let i = index * 4;
        i16::from_le_bytes([data[i], data[i + 1]])
    }

    #[test]
    fn stereo_endianness_and_silence() {
        assert_eq!(BLOCK_BYTES, 3840);
        let input = [0x34, 0x12, 0xfe, 0xff].repeat(BLOCK_SAMPLES);
        let mut out = tone(0);
        let mut mixer = CarPlayMixer::new();
        mixer.mix_block(&[(MainMedia, &input)], &mut out).unwrap();
        assert_eq!(input, out);
        mixer.mix_block(&[], &mut out).unwrap();
        assert_eq!(out, tone(0));
    }

    #[test]
    fn attack_hold_release_for_both_prompts() {
        for role in [AltNav, Siri] {
            let mut mixer = CarPlayMixer::new();
            let media = tone(10_000);
            let mut out = tone(0);
            mixer.mix_block(&[(MainMedia, &media), (role, &tone(500))], &mut out).unwrap();
            assert!(left(&out, 0) > 10_480);
            assert_eq!(left(&out, 959), 3500);
            assert!((1..960).all(|i| left(&out, i) < left(&out, i - 1)));
            for _ in 0..HOLD_BLOCKS {
                mixer.mix_block(&[(MainMedia, &media)], &mut out).unwrap();
                assert_eq!(out, tone(3000));
            }
            for step in 1..=5 {
                mixer.mix_block(&[(MainMedia, &media)], &mut out).unwrap();
                assert!((1..960).all(|i| left(&out, i) > left(&out, i - 1)));
                assert_eq!(left(&out, 959), 3000 + step * 1400);
            }
        }
    }

    #[test]
    fn retrigger_refreshes_hold_and_call_stays_full_gain() {
        let mut mixer = CarPlayMixer::new();
        let mut out = tone(0);
        let media = tone(10_000);
        mixer.mix_block(&[(AltNav, &tone(100))], &mut out).unwrap();
        for _ in 0..HOLD_BLOCKS {
            mixer.mix_block(&[], &mut out).unwrap();
        }
        mixer.mix_block(&[(Siri, &tone(500)), (VoiceCall, &tone(2000)),
                          (MainMedia, &media)], &mut out).unwrap();
        assert_eq!(out, tone(5500));
        mixer.mix_block(&[(MainMedia, &media)], &mut out).unwrap();
        assert_eq!(out, tone(3000));
    }

    #[test]
    fn limiter_is_symmetric_and_bounded() {
        assert_eq!(limit(28_000.0), 28_000);
        assert_eq!(limit(-28_000.0), -28_000);
        assert!(limit(30_000.0) > 28_000 && limit(30_000.0) < 30_000);
        assert_eq!(limit(-40_000.0), -limit(40_000.0));
        let loud = tone(i16::MAX);
        let mut out = tone(0);
        CarPlayMixer::new().mix_block(&[(MainMedia, &loud), (VoiceCall, &loud),
            (AltNav, &loud), (Siri, &loud)], &mut out).unwrap();
        assert!((32_000..i16::MAX).contains(&left(&out, 0)));
    }

    #[test]
    fn invalid_blocks_are_atomic() {
        let mut mixer = CarPlayMixer::new();
        let data = tone(1000);
        let mut out = tone(42);
        assert_eq!(mixer.mix_block(&[(Siri, &data), (MainMedia, &data[..3])], &mut out),
                   Err(MixError::Misaligned));
        assert_eq!(mixer.mix_block(&[], &mut out[..3839]), Err(MixError::Misaligned));
        assert_eq!(mixer.mix_block(&[], &mut out[..4]), Err(MixError::WrongBlockSize));
        assert_eq!(mixer.mix_block(&[(MainMedia, &data[..4])], &mut out),
                   Err(MixError::WrongBlockSize));
        assert_eq!(mixer.mix_block(&[(Siri, &data), (Siri, &data)], &mut out),
                   Err(MixError::DuplicateRole));
        assert_eq!(out, tone(42));
        mixer.mix_block(&[(MainMedia, &data)], &mut out).unwrap();
        assert_eq!(out, data);
    }
}
