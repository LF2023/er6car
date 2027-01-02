use std::io::{self, ErrorKind};

#[derive(Debug, PartialEq, Eq)]
pub struct Wav {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid or unsupported PCM WAV")
}

fn check(ok: bool) -> io::Result<()> {
    if ok { Ok(()) } else { Err(invalid()) }
}

fn format(rate: u32, channels: u16) -> io::Result<[u8; 16]> {
    check(matches!(rate, 8000 | 16000 | 44100 | 48000) && matches!(channels, 1 | 2))?;
    let align = channels * 2;
    let mut fmt = [0; 16];
    fmt[..2].copy_from_slice(&1u16.to_le_bytes());
    fmt[2..4].copy_from_slice(&channels.to_le_bytes());
    fmt[4..8].copy_from_slice(&rate.to_le_bytes());
    fmt[8..12].copy_from_slice(&(rate * u32::from(align)).to_le_bytes());
    fmt[12..14].copy_from_slice(&align.to_le_bytes());
    fmt[14..].copy_from_slice(&16u16.to_le_bytes());
    Ok(fmt)
}

fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize
}

impl Wav {
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        check(bytes.len() >= 12 && &bytes[..4] == b"RIFF"
            && &bytes[8..12] == b"WAVE" && word(&bytes[4..]) == bytes.len() - 8)?;
        let mut rest = &bytes[12..];
        let mut fmt = None;
        let mut data = None;
        while !rest.is_empty() {
            check(rest.len() >= 8)?;
            let id = &rest[..4];
            let n = word(&rest[4..]);
            rest = &rest[8..];
            check(n <= rest.len() && rest.len() - n >= n % 2)?;
            let chunk = &rest[..n];
            rest = &rest[n + n % 2..];
            match id {
                b"fmt " => {
                    check(fmt.is_none() && (n == 16 || (n == 18 && chunk[16..] == [0, 0])))?;
                    let channels = u16::from_le_bytes([chunk[2], chunk[3]]);
                    let rate = word(&chunk[4..]) as u32;
                    check(chunk[..16] == format(rate, channels)?)?;
                    fmt = Some((rate, channels));
                }
                b"data" => {
                    check(fmt.is_some() && data.is_none())?;
                    data = Some(chunk);
                }
                _ => {}
            }
        }
        let (rate, channels) = fmt.ok_or_else(invalid)?;
        let raw = data.ok_or_else(invalid)?;
        check(!raw.is_empty() && raw.len() % (2 * channels as usize) == 0)?;
        let samples = raw.chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        Ok(Self { rate, channels, samples })
    }

    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let fmt = format(self.rate, self.channels)?;
        check(!self.samples.is_empty() && self.samples.len() % self.channels as usize == 0)?;
        let len = self.samples.len().checked_mul(2).ok_or_else(invalid)?;
        check(len <= (u32::MAX - 36) as usize && len <= isize::MAX as usize - 44)?;
        let mut out = Vec::with_capacity(44 + len);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + len as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&fmt);
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(len as u32).to_le_bytes());
        for s in &self.samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        Ok(out)
    }
}
