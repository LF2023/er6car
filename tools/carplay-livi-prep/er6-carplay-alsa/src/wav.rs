//! Canonical 44-byte PCM WAV header, little-endian interleaved samples.
#[derive(Debug, PartialEq, Eq)]
pub struct Wav {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

fn layout(rate: u32, channels: u16) -> Result<(u16, u32), &'static str> {
    if rate == 0 || !(1..=2).contains(&channels) {
        return Err("invalid format");
    }
    let align = channels * 2;
    let bytes = rate.checked_mul(u32::from(align)).ok_or("byte rate overflow")?;
    Ok((align, bytes))
}

impl Wav {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let (align, bytes) = layout(self.rate, self.channels)?;
        let size = u32::try_from(self.samples.len()).ok()
            .and_then(|n| n.checked_mul(2)).ok_or("data too large")?;
        let riff = size.checked_add(36).ok_or("RIFF too large")?;
        if size % u32::from(align) != 0 {
            return Err("partial frame");
        }
        let mut data = Vec::new();
        data.try_reserve_exact(self.samples.len().checked_mul(2)
            .and_then(|n| n.checked_add(44)).ok_or("file too large")?)
            .map_err(|_| "allocation failed")?;
        data.extend_from_slice(b"RIFF");
        data.extend(riff.to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        data.extend(16u32.to_le_bytes());
        data.extend(1u16.to_le_bytes());
        data.extend(self.channels.to_le_bytes());
        data.extend(self.rate.to_le_bytes());
        data.extend(bytes.to_le_bytes());
        data.extend(align.to_le_bytes());
        data.extend(16u16.to_le_bytes());
        data.extend_from_slice(b"data");
        data.extend(size.to_le_bytes());
        for sample in &self.samples {
            data.extend(sample.to_le_bytes());
        }
        Ok(data)
    }

    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < 44 || &data[..4] != b"RIFF" || &data[8..16] != b"WAVEfmt "
            || &data[36..40] != b"data"
        {
            return Err("expected canonical PCM WAV");
        }
        let word = |i: usize| u16::from_le_bytes([data[i], data[i+1]]);
        let long = |i: usize| u32::from_le_bytes([data[i], data[i+1], data[i+2], data[i+3]]);
        if long(4) as usize != data.len() - 8 || long(40) as usize != data.len() - 44 {
            return Err("length mismatch");
        }
        if long(16) != 16 || word(20) != 1 || word(34) != 16 {
            return Err("expected PCM16");
        }
        let channels = word(22);
        let rate = long(24);
        let (align, bytes) = layout(rate, channels)?;
        if word(32) != align || long(28) != bytes || long(40) % u32::from(align) != 0 {
            return Err("invalid PCM layout");
        }
        let samples = data[44..].chunks_exact(2)
            .map(|p| i16::from_le_bytes([p[0],p[1]])).collect();
        Ok(Self { rate, channels, samples })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Wav {
        Wav { rate: 48000, channels: 2, samples: vec![i16::MIN, -1, 0, i16::MAX] }
    }

    #[test]
    fn stereo_roundtrip() {
        let data = example().encode().unwrap();
        assert_eq!(&data[44..], &[0,128,255,255,0,0,255,127]);
        assert_eq!(Wav::decode(&data).unwrap(), example());
    }

    #[test]
    fn mono_empty_and_nonempty() {
        for samples in [vec![], vec![1,2,3]] {
            let w = Wav { rate: 16000, channels: 1, samples };
            assert_eq!(Wav::decode(&w.encode().unwrap()).unwrap(), w);
        }
    }

    #[test]
    fn every_truncation() {
        let data = example().encode().unwrap();
        for n in 0..data.len() {
            assert!(Wav::decode(&data[..n]).is_err());
        }
    }

    #[test]
    fn corrupt_fields() {
        for offset in [0,4,8,12,16,20,22,24,28,32,34,36,40] {
            let mut data = example().encode().unwrap();
            data[offset] ^= 1;
            assert!(Wav::decode(&data).is_err(), "offset {}", offset);
        }
    }

    #[test]
    fn trailing_bytes() {
        let mut data = example().encode().unwrap();
        data.push(0);
        assert!(Wav::decode(&data).is_err());
    }

    #[test]
    fn incomplete_stereo_frame() {
        let mut data = example().encode().unwrap();
        data.truncate(50);
        data[4] = 42;
        data[40] = 6;
        assert!(Wav::decode(&data).is_err());
        let mut w = example();
        w.samples.pop();
        assert!(w.encode().is_err());
    }

    #[test]
    fn invalid_rates_and_channels() {
        for rate in [0, u32::MAX] {
            assert!(Wav { rate, ..example() }.encode().is_err());
        }
        assert!(Wav { channels: 3, ..example() }.encode().is_err());
    }
}
