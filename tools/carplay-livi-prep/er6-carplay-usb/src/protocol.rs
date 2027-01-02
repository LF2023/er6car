//! Little-endian framing. Unknown message types remain opaque.

pub const MAGIC: u32 = 0x55aa55aa;
pub const HEADER_SIZE: usize = 16;
pub const MAX_PAYLOAD: usize = 2 * 1024 * 1024;

pub const OPEN: u32 = 0x01;
pub const TOUCH: u32 = 0x05;
pub const VIDEO: u32 = 0x06;
pub const AUDIO: u32 = 0x07;
pub const COMMAND: u32 = 0x08;
pub const BOX_SETTINGS: u32 = 0x19;
pub const HEARTBEAT: u32 = 0xaa;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    BadMagic,
    BadTypeCheck,
    PayloadTooLarge,
    Truncated,
    Poisoned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub payload_len: u32,
    pub msg_type: u32,
}

impl Header {
    pub fn encode(self) -> Result<[u8; HEADER_SIZE], Error> {
        if self.payload_len > MAX_PAYLOAD as u32 {
            return Err(Error::PayloadTooLarge);
        }
        let mut bytes = [0; HEADER_SIZE];
        let words = [MAGIC, self.payload_len, self.msg_type, !self.msg_type];
        for (chunk, word) in bytes.chunks_exact_mut(4).zip(words) {
            chunk.copy_from_slice(&word.to_le_bytes());
        }
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8; HEADER_SIZE]) -> Result<Self, Error> {
        let word = |i: usize| {
            u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]])
        };
        if word(0) != MAGIC {
            return Err(Error::BadMagic);
        }
        let payload_len = word(4);
        let msg_type = word(8);
        if word(12) != !msg_type {
            return Err(Error::BadTypeCheck);
        }
        if payload_len > MAX_PAYLOAD as u32 {
            return Err(Error::PayloadTooLarge);
        }
        Ok(Self { payload_len, msg_type })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub msg_type: u32,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        if self.payload.len() > MAX_PAYLOAD {
            return Err(Error::PayloadTooLarge);
        }
        let header = Header {
            msg_type: self.msg_type,
            payload_len: self.payload.len() as u32,
        };
        let mut bytes = Vec::with_capacity(HEADER_SIZE + self.payload.len());
        bytes.extend_from_slice(&header.encode()?);
        bytes.extend_from_slice(&self.payload);
        Ok(bytes)
    }
}

#[derive(Default)]
pub struct FrameDecoder {
    bytes: [u8; HEADER_SIZE],
    used: usize,
    header: Option<Header>,
    payload: Vec<u8>,
    poisoned: bool,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// A malformed header invalidates this whole call and all subsequent feeds.
    /// Start a new decoder only at a new trusted stream boundary.
    pub fn feed(&mut self, mut input: &[u8]) -> Result<Vec<Frame>, Error> {
        if self.poisoned {
            return Err(Error::Poisoned);
        }
        let mut frames = Vec::new();
        while !input.is_empty() {
            let header = if let Some(header) = self.header {
                header
            } else {
                let n = (HEADER_SIZE - self.used).min(input.len());
                self.bytes[self.used..self.used + n].copy_from_slice(&input[..n]);
                self.used += n;
                input = &input[n..];
                if self.used < HEADER_SIZE {
                    break;
                }
                self.poisoned = true;
                let header = Header::decode(&self.bytes)?;
                self.poisoned = false;
                self.used = 0;
                self.header = Some(header);
                header
            };

            let remaining = header.payload_len as usize - self.payload.len();
            let n = remaining.min(input.len());
            self.payload.extend_from_slice(&input[..n]);
            input = &input[n..];
            if n == remaining {
                frames.push(Frame {
                    msg_type: header.msg_type,
                    payload: std::mem::take(&mut self.payload),
                });
                self.header = None;
            }
        }
        Ok(frames)
    }

    pub fn finish(self) -> Result<(), Error> {
        if self.poisoned {
            Err(Error::Poisoned)
        } else if self.used != 0 || self.header.is_some() {
            Err(Error::Truncated)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Frame {
        Frame { msg_type: VIDEO, payload: vec![0, 255, 1] }
    }

    fn heartbeat() -> [u8; HEADER_SIZE] {
        [0xaa, 0x55, 0xaa, 0x55, 0, 0, 0, 0, 0xaa, 0, 0, 0, 0x55, 255, 255, 255]
    }

    #[test]
    fn exact_heartbeat_wire_bytes() {
        let header = Header { payload_len: 0, msg_type: HEARTBEAT };
        assert_eq!(header.encode().unwrap(), heartbeat());
        assert_eq!(Header::decode(&heartbeat()), Ok(header));
    }

    #[test]
    fn header_round_trip() {
        for msg_type in [OPEN, TOUCH, VIDEO, AUDIO, COMMAND, BOX_SETTINGS, HEARTBEAT, u32::MAX] {
            let header = Header { payload_len: 0x12345, msg_type };
            let bytes = header.encode().unwrap();
            assert_eq!(&bytes[4..8], &[0x45, 0x23, 1, 0]);
            assert_eq!(Header::decode(&bytes), Ok(header));
        }
    }

    #[test]
    fn byte_at_a_time() {
        let mut decoder = FrameDecoder::new();
        let bytes = sample().encode().unwrap();
        for byte in &bytes[..bytes.len() - 1] {
            assert!(decoder.feed(&[*byte]).unwrap().is_empty());
        }
        assert_eq!(decoder.feed(&[1]).unwrap(), vec![sample()]);
        decoder.finish().unwrap();
    }

    #[test]
    fn coalesced_frames_at_every_split() {
        let ping = Frame { msg_type: HEARTBEAT, payload: vec![] };
        let bytes = [heartbeat().to_vec(), sample().encode().unwrap(), heartbeat().to_vec()].concat();
        for i in 0..=bytes.len() {
            let mut decoder = FrameDecoder::new();
            let mut frames = decoder.feed(&bytes[..i]).unwrap();
            frames.extend(decoder.feed(&bytes[i..]).unwrap());
            assert_eq!(frames, vec![ping.clone(), sample(), ping.clone()]);
            decoder.finish().unwrap();
        }
    }

    #[test]
    fn rejects_bad_magic_and_stays_closed() {
        let mut bytes = heartbeat();
        bytes[0] ^= 1;
        let mut decoder = FrameDecoder::new();
        assert_eq!(decoder.feed(&bytes), Err(Error::BadMagic));
        assert_eq!(decoder.feed(&heartbeat()), Err(Error::Poisoned));
        assert_eq!(decoder.finish(), Err(Error::Poisoned));
    }

    #[test]
    fn rejects_bad_check_even_after_valid_frame() {
        let mut bytes = heartbeat();
        bytes[15] ^= 1;
        let mut decoder = FrameDecoder::new();
        assert_eq!(decoder.feed(&[heartbeat(), bytes].concat()), Err(Error::BadTypeCheck));
        assert_eq!(decoder.feed(&[]), Err(Error::Poisoned));
    }

    #[test]
    fn rejects_oversize_before_body() {
        for len in [MAX_PAYLOAD as u32 + 1, u32::MAX] {
            let mut bytes = heartbeat();
            bytes[4..8].copy_from_slice(&len.to_le_bytes());
            assert_eq!(FrameDecoder::new().feed(&bytes), Err(Error::PayloadTooLarge));
        }
    }

    #[test]
    fn rejects_oversize_encoding() {
        let frame = Frame { msg_type: AUDIO, payload: vec![0; MAX_PAYLOAD + 1] };
        assert_eq!(frame.encode(), Err(Error::PayloadTooLarge));
        let header = Header { msg_type: VIDEO, payload_len: u32::MAX };
        assert_eq!(header.encode(), Err(Error::PayloadTooLarge));
    }

    #[test]
    fn accepts_exact_limit() {
        let frame = Frame { msg_type: VIDEO, payload: vec![42; MAX_PAYLOAD] };
        let bytes = frame.encode().unwrap();
        assert_eq!(FrameDecoder::new().feed(&bytes).unwrap(), vec![frame]);
    }

    #[test]
    fn rejects_truncated_header_or_body() {
        let bytes = sample().encode().unwrap();
        for i in 1..bytes.len() {
            let mut decoder = FrameDecoder::new();
            assert!(decoder.feed(&bytes[..i]).unwrap().is_empty());
            assert_eq!(decoder.finish(), Err(Error::Truncated));
        }
    }
}
