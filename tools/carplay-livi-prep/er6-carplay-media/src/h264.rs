//! One complete Annex-B access unit or parameter-set packet per push.
pub const MAX_FRAME: usize = 2 * 1024 * 1024;
const PREFIX: &[u8] = &[0, 0, 0, 1];

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    TooLarge,
    InvalidAnnexB,
}

#[derive(Debug, PartialEq, Eq)]
pub enum NalType {
    Sps,
    Pps,
    Idr,
    NonIdr,
    Aud,
    Sei,
    Other(u8),
}

pub fn classify(header: u8) -> NalType {
    match header & 31 {
        7 => NalType::Sps,
        8 => NalType::Pps,
        5 => NalType::Idr,
        1 => NalType::NonIdr,
        9 => NalType::Aud,
        6 => NalType::Sei,
        n => NalType::Other(n),
    }
}

fn prefix(data: &[u8]) -> Option<usize> {
    data.windows(3).position(|w| w == [0, 0, 1])
}

/// Borrow payloads including the NAL header. Skip empty units and padding.
pub fn split_annex_b(data: &[u8]) -> Result<impl Iterator<Item = &[u8]>, Error> {
    if data.len() > MAX_FRAME {
        return Err(Error::TooLarge);
    }
    let first = prefix(data).ok_or(Error::InvalidAnnexB)?;
    if data[..first].iter().any(|&b| b != 0) {
        return Err(Error::InvalidAnnexB);
    }
    let mut rest = &data[first + 3..];
    Ok(std::iter::from_fn(move || {
        while !rest.is_empty() {
            let end = prefix(rest).unwrap_or(rest.len());
            let unit = &rest[..end];
            rest = rest.get(end + 3..).unwrap_or_default();
            if let Some(last) = unit.iter().rposition(|&b| b != 0) {
                return Some(&unit[..=last]);
            }
        }
        None
    }))
}

#[derive(Default)]
pub struct DecoderBootCache {
    sps: Vec<u8>,
    pps: Vec<u8>,
    ready: bool,
}

fn append(out: &mut Vec<u8>, unit: &[u8]) -> Result<(), Error> {
    if PREFIX.len() + unit.len() > MAX_FRAME - out.len() {
        return Err(Error::TooLarge);
    }
    out.extend_from_slice(PREFIX);
    out.extend_from_slice(unit);
    Ok(())
}

impl DecoderBootCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call after decoder reset to wait for another IDR with cached parameters.
    pub fn reset_decoder(&mut self) {
        self.ready = false;
    }

    pub fn push(&mut self, frame: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        let mut sps = None;
        let mut pps = None;
        let mut boot = Vec::new();
        let mut seen = false;
        for unit in split_annex_b(frame)? {
            if unit[0] & 0x80 != 0 {
                return Err(Error::InvalidAnnexB);
            }
            seen = true;
            match classify(unit[0]) {
                NalType::Sps => sps = Some(unit),
                NalType::Pps => pps = Some(unit),
                NalType::Idr if !self.ready && boot.is_empty() => {
                    let a = sps.unwrap_or(&self.sps);
                    let b = pps.unwrap_or(&self.pps);
                    if a.is_empty() || b.is_empty() {
                        continue;
                    }
                    append(&mut boot, a)?;
                    append(&mut boot, b)?;
                }
                _ => {}
            }
            if !boot.is_empty() {
                append(&mut boot, unit)?;
            }
        }
        if !seen {
            return Err(Error::InvalidAnnexB);
        }
        if let Some(a) = sps {
            self.sps = a.to_vec();
        }
        if let Some(b) = pps {
            self.pps = b.to_vec();
        }
        if self.ready {
            Ok(Some(frame.to_vec()))
        } else if boot.is_empty() {
            Ok(None)
        } else {
            self.ready = true;
            Ok(Some(boot))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPS: &[u8] = &[0, 0, 1, 0x67, 2];
    const PPS: &[u8] = &[0, 0, 1, 0x68];
    const IDR: &[u8] = &[0, 0, 1, 0x65];
    const P: &[u8] = &[0, 0, 1, 0x41];
    const BOOT: &[u8] = &[0, 0, 0, 1, 103, 2, 0, 0, 0, 1, 104, 0, 0, 0, 1, 101];

    #[test]
    fn mixed_prefixes() {
        let data = [SPS, &[0], PPS, P].concat();
        let units: Vec<_> = split_annex_b(&data).unwrap().collect();
        assert_eq!(units, [&SPS[3..], &PPS[3..], &P[3..]]);
    }

    #[test]
    fn padding_empty_and_escaped_bytes() {
        let data = [0, 0, 0, 1, 0, 0, 1, 6, 0, 0, 3, 1, 0, 0];
        assert_eq!(split_annex_b(&data).unwrap().collect::<Vec<_>>(), [&data[7..12]]);
    }

    #[test]
    fn types() {
        use NalType::*;
        assert_eq!([103, 104, 101, 65, 9, 6, 12].map(classify),
                   [Sps, Pps, Idr, NonIdr, Aud, Sei, Other(12)]);
    }

    #[test]
    fn wait_for_fresh_keyframe() {
        let mut c = DecoderBootCache::new();
        for packet in [P, SPS, IDR, PPS, P] {
            assert_eq!(c.push(packet), Ok(None));
        }
        assert_eq!(c.push(IDR).unwrap().unwrap(), BOOT);
        assert_eq!(c.push(P), Ok(Some(P.to_vec())));
    }

    #[test]
    fn latest_sets_and_multiple_slices() {
        let mut c = DecoderBootCache::new();
        assert_eq!(c.push(&[0, 0, 1, 103, 7]), Ok(None));
        let packet = [SPS, PPS, P, IDR, IDR].concat();
        assert_eq!(c.push(&packet), Ok(Some([BOOT, &[0], IDR].concat())));
    }

    #[test]
    fn rearm() {
        let mut c = DecoderBootCache::new();
        assert_eq!(c.push(BOOT), Ok(Some(BOOT.to_vec())));
        c.reset_decoder();
        assert_eq!(c.push(P), Ok(None));
        assert_eq!(c.push(IDR).unwrap().unwrap(), BOOT);
    }

    #[test]
    fn invalid_packet() {
        for data in [&[1, 2][..], &[0, 0, 1], &[0, 0, 1, 255]] {
            assert_eq!(DecoderBootCache::new().push(data), Err(Error::InvalidAnnexB));
        }
    }

    #[test]
    fn oversized_input() {
        assert_eq!(DecoderBootCache::new().push(&vec![1; MAX_FRAME + 1]), Err(Error::TooLarge));
    }

    #[test]
    fn bootstrap_limit_is_transactional() {
        let mut c = DecoderBootCache::new();
        assert_eq!(c.push(SPS), Ok(None));
        assert_eq!(c.push(PPS), Ok(None));
        let mut data = IDR.to_vec();
        data.resize(MAX_FRAME, 2);
        assert_eq!(c.push(&data), Err(Error::TooLarge));
        assert_eq!(c.push(P), Ok(None));
        assert_eq!(c.push(IDR).unwrap().unwrap(), BOOT);
    }
}
