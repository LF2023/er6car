//! Interleaved PCM. Each push must contain whole input frames.
const RATES: [u32; 5] = [8000, 16000, 24000, 44100, 48000];

pub struct Resampler {
    input: u32,
    output: u32,
    channels: usize,
    width: usize,
    previous: Option<[i16; 2]>,
    // Distance from previous to next output, in 1/output input frames.
    phase: u32,
}

impl Resampler {
    pub fn new(input: u32, channels: usize, output: u32, width: usize)
        -> Result<Self, &'static str>
    {
        if !RATES.contains(&input) || !RATES.contains(&output) {
            return Err("unsupported rate");
        }
        if !(1..=2).contains(&channels) || !(1..=2).contains(&width) {
            return Err("expected mono or stereo");
        }
        Ok(Self { input, output, channels, width, previous: None, phase: 0 })
    }

    pub fn push(&mut self, samples: &[i16]) -> Result<Vec<i16>, &'static str> {
        if !samples.chunks_exact(self.channels).remainder().is_empty() {
            return Err("partial PCM frame");
        }
        let mut result = Vec::new();
        for frame in samples.chunks_exact(self.channels) {
            let left = frame[0];
            let right = frame[self.channels - 1];
            let current = if self.width == 1 {
                [((i32::from(left) + i32::from(right)) / 2) as i16, 0]
            } else {
                [left, right]
            };
            if let Some(prev) = self.previous {
                while self.phase <= self.output {
                    let t = i64::from(self.phase);
                    let scale = i64::from(self.output);
                    for c in 0..self.width {
                        let value = i64::from(prev[c]) * (scale - t)
                            + i64::from(current[c]) * t;
                        result.push((value / scale) as i16);
                    }
                    self.phase += self.input;
                }
                self.phase -= self.output;
            } else {
                result.extend_from_slice(&current[..self.width]);
                self.phase = self.input;
            }
            self.previous = Some(current);
        }
        Ok(result)
    }

    /// Hold the last sample up to the exclusive end time, then reset.
    pub fn finish(&mut self) -> Vec<i16> {
        let mut tail = Vec::new();
        if let Some(last) = self.previous.take() {
            while self.phase < self.output {
                tail.extend_from_slice(&last[..self.width]);
                self.phase += self.input;
            }
        }
        self.phase = 0;
        tail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(rate: u32, channels: usize, out: u32, width: usize, data: &[i16]) -> Vec<i16> {
        let mut r = Resampler::new(rate, channels, out, width).unwrap();
        let mut pcm = r.push(data).unwrap();
        pcm.extend(r.finish());
        pcm
    }

    #[test]
    fn cd_to_native() {
        assert_eq!(convert(44100, 2, 48000, 2, &[42; 882]), vec![42; 960]);
    }

    #[test]
    fn triple_with_interpolation() {
        assert_eq!(convert(16000, 1, 48000, 1, &[-300, 300]), [-300,-100,100,300,300,300]);
    }

    #[test]
    fn uplink() {
        assert_eq!(convert(48000, 2, 16000, 1, &[2,4,6,8,10,12,14,16,18,20,22,24]), [3,15]);
    }

    #[test]
    fn duplicate_mono() {
        assert_eq!(convert(24000, 1, 48000, 2, &[0,10]), [0,0,5,5,10,10,10,10]);
    }

    #[test]
    fn downmix_extremes() {
        assert_eq!(convert(48000, 2, 48000, 1, &[32767,32767,-32768,-32768]), [32767,-32768]);
    }

    #[test]
    fn telephone_rate() {
        assert_eq!(convert(8000, 1, 48000, 2, &[7]), [7; 12]);
    }

    #[test]
    fn arbitrary_boundaries() {
        let data: Vec<i16> = (0..2002).map(|i| (i * 7919) as i16).collect();
        for (rate, out) in [(44100,48000), (48000,16000), (8000,48000)] {
            let expected = convert(rate, 2, out, 2, &data);
            for size in [2, 14, 88, 254] {
                let mut r = Resampler::new(rate, 2, out, 2).unwrap();
                let mut actual = Vec::new();
                for chunk in data.chunks(size) {
                    actual.extend(r.push(chunk).unwrap());
                }
                actual.extend(r.finish());
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn invalid_formats() {
        assert!(Resampler::new(22050, 1, 48000, 2).is_err());
        assert!(Resampler::new(8000, 0, 48000, 2).is_err());
        assert!(Resampler::new(8000, 1, 48000, 3).is_err());
    }

    #[test]
    fn partial_rejected_and_reset() {
        let mut r = Resampler::new(16000, 2, 48000, 1).unwrap();
        assert!(r.push(&[3]).is_err());
        assert_eq!(r.push(&[1,3]).unwrap(), [2]);
        assert!(r.push(&[]).unwrap().is_empty());
        assert_eq!(r.finish(), [2,2]);
        assert!(r.finish().is_empty());
        assert_eq!(r.push(&[4,6]).unwrap(), [5]);
    }
}
