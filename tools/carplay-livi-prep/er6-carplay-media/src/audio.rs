//! Interleaved signed 16-bit little-endian PCM.
use std::collections::VecDeque;

pub const MAX_BYTES: usize = 512 * 1024;
pub const CHUNK_MS: usize = 20;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidFormat,
    InvalidCapacity,
    UnalignedInput,
    WrongOutputSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pcm {
    pub decode_type: u32,
    pub channels: u8,
}

impl Pcm {
    pub fn chunk_bytes(self) -> Result<usize, Error> {
        match (self.decode_type, self.channels) {
            (44100 | 48000 | 16000 | 8000, 1 | 2) => {
                Ok(self.decode_type as usize * CHUNK_MS / 1000 * self.channels as usize * 2)
            }
            _ => Err(Error::InvalidFormat),
        }
    }
}

pub struct Chunker {
    queue: VecDeque<u8>,
    limit: usize,
    stride: usize,
    chunk: usize,
    dropped: u64,
}

impl Chunker {
    pub fn new(pcm: Pcm, chunks: usize) -> Result<Self, Error> {
        let chunk = pcm.chunk_bytes()?;
        if chunks == 0 || chunks > MAX_BYTES / chunk {
            return Err(Error::InvalidCapacity);
        }
        let limit = chunks * chunk;
        Ok(Self {
            queue: VecDeque::with_capacity(limit),
            limit,
            stride: pcm.channels as usize * 2,
            chunk,
            dropped: 0,
        })
    }

    /// Number of discarded sample frames (all channels at one instant).
    pub fn dropped_frames(&self) -> u64 {
        self.dropped
    }

    /// Retain the newest complete sample frames, even for a very large write.
    pub fn push(&mut self, input: &[u8]) -> Result<(), Error> {
        if input.len() % self.stride != 0 {
            return Err(Error::UnalignedInput);
        }
        let excess = input.len().saturating_sub(self.limit - self.queue.len());
        let old = excess.min(self.queue.len());
        drop(self.queue.drain(..old));
        self.dropped = self.dropped.saturating_add((excess / self.stride) as u64);
        self.queue.extend(input[excess - old..].iter().copied());
        Ok(())
    }

    /// Fill one 20 ms buffer. Return the byte count before silence padding.
    pub fn read_chunk(&mut self, out: &mut [u8]) -> Result<usize, Error> {
        if out.len() != self.chunk {
            return Err(Error::WrongOutputSize);
        }
        let n = out.len().min(self.queue.len());
        for (dst, byte) in out[..n].iter_mut().zip(self.queue.drain(..n)) {
            *dst = byte;
        }
        out[n..].fill(0);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONO: Pcm = Pcm { decode_type: 16000, channels: 1 };
    const STEREO: Pcm = Pcm { decode_type: 48000, channels: 2 };

    #[test]
    fn stereo_slices() {
        let mut q = Chunker::new(STEREO, 2).unwrap();
        q.push(&[1; 3840]).unwrap();
        q.push(&[2; 3840]).unwrap();
        let mut out = [0; 3840];
        for value in [1, 2] {
            assert_eq!(q.read_chunk(&mut out), Ok(3840));
            assert_eq!(out, [value; 3840]);
        }
    }

    #[test]
    fn mono_fragments() {
        let mut q = Chunker::new(MONO, 1).unwrap();
        q.push(&[1; 200]).unwrap();
        q.push(&[2; 440]).unwrap();
        let mut out = [0; 640];
        assert_eq!(q.read_chunk(&mut out), Ok(640));
        assert_eq!(&out[199..201], &[1, 2]);
    }

    #[test]
    fn underrun() {
        let mut q = Chunker::new(MONO, 1).unwrap();
        q.push(&[1, 2]).unwrap();
        let mut out = [9; 640];
        assert_eq!(q.read_chunk(&mut out), Ok(2));
        assert_eq!(&out[..2], &[1, 2]);
        assert_eq!(out[2..], [0; 638]);
        assert_eq!(q.read_chunk(&mut out), Ok(0));
        assert_eq!(out, [0; 640]);
    }

    #[test]
    fn overflow_drops_oldest() {
        let mut q = Chunker::new(STEREO, 1).unwrap();
        q.push(&[1; 3840]).unwrap();
        q.push(&[2; 8]).unwrap();
        assert_eq!(q.dropped_frames(), 2);
        let mut out = [0; 3840];
        q.read_chunk(&mut out).unwrap();
        assert_eq!(&out[3831..3833], &[1, 2]);
    }

    #[test]
    fn huge_write() {
        let mut q = Chunker::new(MONO, 1).unwrap();
        q.push(&[1; 4]).unwrap();
        q.push(&vec![2; MAX_BYTES]).unwrap();
        assert_eq!(q.dropped_frames(), ((MAX_BYTES + 4 - 640) / 2) as u64);
        assert_eq!(q.queue.len(), 640);
        assert!(q.queue.capacity() <= MAX_BYTES);
    }

    #[test]
    fn limits() {
        for n in [0, MAX_BYTES / 640 + 1, usize::MAX] {
            assert!(matches!(Chunker::new(MONO, n), Err(Error::InvalidCapacity)));
        }
        assert!(Chunker::new(MONO, MAX_BYTES / 640).is_ok());
    }

    #[test]
    fn formats() {
        assert_eq!(Pcm { decode_type: 44100, channels: 2 }.chunk_bytes(), Ok(3528));
        assert_eq!(Pcm { decode_type: 8000, channels: 1 }.chunk_bytes(), Ok(320));
        assert!(Pcm { channels: 3, ..MONO }.chunk_bytes().is_err());
        assert!(Pcm { decode_type: 0, ..MONO }.chunk_bytes().is_err());
    }

    #[test]
    fn reject_partial_samples_and_wrong_buffer() {
        let mut q = Chunker::new(STEREO, 1).unwrap();
        assert_eq!(q.push(&[1, 2]), Err(Error::UnalignedInput));
        assert_eq!(q.read_chunk(&mut [0; 2]), Err(Error::WrongOutputSize));
    }
}
