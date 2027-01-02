//! 48 kHz stereo. Gain advances once per stereo frame.
pub const ATTACK: i32 = 1920;
pub const RELEASE: i32 = 5760;
pub const UNITY: i32 = 65536;
pub const DUCK: i32 = 16462; // round(65536 * 10^(-12/20))

pub struct Mixer {
    gain: i32,
    start: i32,
    target: i32,
    elapsed: i32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self { gain: UNITY, start: UNITY, target: UNITY, elapsed: RELEASE }
    }
}

// Quadratic knee with slope 1 at entry and 0 at saturation.
fn limit(sum: i32) -> i16 {
    let ceiling = if sum < 0 { 32768 } else { 32767 };
    let knee = ceiling - 4096;
    let x = (sum.abs() - knee).clamp(0, 8192);
    let magnitude = sum.abs().min(knee) + x - (x * x + 8192) / 16384;
    (sum.signum() * magnitude).clamp(-32768, 32767) as i16
}

impl Mixer {
    pub fn gain_q16(&self) -> i32 {
        self.gain
    }

    fn advance(&mut self, active: bool) {
        let target = if active { DUCK } else { UNITY };
        let duration = if active { ATTACK } else { RELEASE };
        if self.target != target {
            self.start = self.gain;
            self.target = target;
            self.elapsed = 0;
        }
        if self.elapsed < duration {
            self.elapsed += 1;
            self.gain = self.start + (target - self.start) * self.elapsed / duration;
        }
    }

    /// Supply the prompt activity flag for the block, including any desired hangover.
    /// An empty stream is zero-filled. Nonempty streams must be aligned.
    pub fn mix(&mut self, media: &[i16], voice: &[i16], active: bool)
        -> Result<Vec<i16>, &'static str>
    {
        self.process(media, voice, Some(active))
    }

    /// Detect nonzero prompt frames independently of input block boundaries.
    pub fn mix_auto(&mut self, media: &[i16], voice: &[i16])
        -> Result<Vec<i16>, &'static str>
    {
        self.process(media, voice, None)
    }

    fn process(&mut self, media: &[i16], voice: &[i16], active: Option<bool>)
        -> Result<Vec<i16>, &'static str>
    {
        let len = media.len().max(voice.len());
        if len & 1 != 0 || [media, voice].iter().any(|s| !s.is_empty() && s.len() != len) {
            return Err("unaligned stereo streams");
        }
        let mut result = Vec::with_capacity(len);
        for i in 0..len {
            if i & 1 == 0 {
                self.advance(active.unwrap_or_else(|| {
                    !voice.is_empty() && (voice[i] != 0 || voice[i + 1] != 0)
                }));
            }
            let sample = i32::from(media.get(i).copied().unwrap_or(0));
            let prompt = i32::from(voice.get(i).copied().unwrap_or(0));
            result.push(limit(sample * self.gain / UNITY + prompt));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &mut Mixer, frames: i32, active: bool) {
        m.mix(&vec![0; frames as usize * 2], &[], active).unwrap();
    }

    #[test]
    fn attack_midpoint_and_end() {
        let mut m = Mixer::default();
        run(&mut m, ATTACK / 2, true);
        assert_eq!(m.gain_q16(), (UNITY + DUCK) / 2);
        run(&mut m, ATTACK / 2, true);
        assert_eq!(m.gain_q16(), DUCK);
    }

    #[test]
    fn hold() {
        let mut m = Mixer::default();
        run(&mut m, ATTACK * 3, true);
        assert_eq!(m.mix(&[16384; 2], &[100; 2], true).unwrap(), [4215; 2]);
    }

    #[test]
    fn release() {
        let mut m = Mixer::default();
        run(&mut m, ATTACK, true);
        run(&mut m, RELEASE / 2, false);
        assert_eq!(m.gain_q16(), (UNITY + DUCK) / 2);
        run(&mut m, RELEASE / 2, false);
        assert_eq!(m.gain_q16(), UNITY);
    }

    #[test]
    fn reversal_is_smooth() {
        let mut m = Mixer::default();
        run(&mut m, ATTACK / 2, true);
        let old = m.gain_q16();
        run(&mut m, 1, false);
        assert!((1..=9).contains(&(m.gain_q16() - old)));
    }

    #[test]
    fn peak_no_wrap() {
        let peaks = [i16::MAX, i16::MIN];
        assert_eq!(Mixer::default().mix(&peaks, &peaks, true).unwrap(), peaks);
    }

    #[test]
    fn knee_is_monotonic() {
        assert!(limit(32000) < 32000);
        assert!((-65536..65534).all(|v| limit(v) <= limit(v + 1)));
    }

    #[test]
    fn silence_and_passthrough() {
        let mut m = Mixer::default();
        assert_eq!(m.mix(&[0; 4], &[], false).unwrap(), [0; 4]);
        assert_eq!(m.mix(&[123,-456], &[0; 2], false).unwrap(), [123,-456]);
        assert_eq!(m.mix(&[], &[123,-456], true).unwrap(), [123,-456]);
    }

    #[test]
    fn auto_right_channel_and_silence() {
        let mut m = Mixer::default();
        let prompt = [0, 5].repeat(ATTACK as usize);
        m.mix_auto(&[], &prompt).unwrap();
        assert_eq!(m.gain_q16(), DUCK);
        m.mix_auto(&vec![0; RELEASE as usize * 2], &[]).unwrap();
        assert_eq!(m.gain_q16(), UNITY);
    }

    #[test]
    fn auto_chunk_independence() {
        let mut m = Mixer::default();
        let prompt = [1, 0, 0, 0, 0, 3].repeat(100);
        let expected = Mixer::default().mix_auto(&[10000; 600], &prompt).unwrap();
        let mut actual = Vec::new();
        for pair in prompt.chunks_exact(2) {
            actual.extend(m.mix_auto(&[10000; 2], pair).unwrap());
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn bad_blocks_do_not_advance() {
        let mut m = Mixer::default();
        assert!(m.mix(&[1], &[], true).is_err());
        assert!(m.mix(&[1; 4], &[1; 2], true).is_err());
        assert_eq!(m.gain_q16(), UNITY);
    }
}
