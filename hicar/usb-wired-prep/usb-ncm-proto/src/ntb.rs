//! NCM 1.0, little endian, 16-bit NTBs. Fixed four-byte alignment profile.
pub const NTH16: u32 = 0x484d434e;
pub const NDP16: u32 = 0x304d434e;
pub const NDP16_CRC: u32 = 0x314d434e;
const HEADER: usize = 12;
const LIMIT: usize = u16::MAX as usize;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Length,
    Signature,
    Alignment,
    Overlap,
    Terminator,
    Crc,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Block<'a> {
    pub sequence: u16,
    /// Payloads in table order, excluding verified CRC trailers.
    pub datagrams: Vec<&'a [u8]>,
}

/// Resulting transfer length. Zero packet size disables padding.
/// At usize::MAX a larger length is unrepresentable and the input is returned.
pub fn pad_avoid_zlp(len: usize, max_packet_size: usize) -> usize {
    if len != 0 && max_packet_size != 0 && len % max_packet_size == 0 {
        len.saturating_add(1)
    } else {
        len
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

// Called only on a checked header or table.
fn word(bytes: &[u8], at: usize) -> usize {
    u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize
}

// One byte per NTB byte, bounded by the 16-bit block size. Also detects cycles.
fn claim(used: &mut [bool], start: usize, len: usize) -> Result<(), Error> {
    if start % 4 != 0 {
        return Err(Error::Alignment);
    }
    let end = start.checked_add(len).ok_or(Error::Length)?;
    let range = used.get_mut(start..end).ok_or(Error::Length)?;
    if range.contains(&true) {
        return Err(Error::Overlap);
    }
    range.fill(true);
    Ok(())
}

pub fn parse(bytes: &[u8]) -> Result<Block<'_>, Error> {
    if !(HEADER..=LIMIT).contains(&bytes.len())
        || word(bytes, 4) != HEADER || word(bytes, 8) != bytes.len()
    {
        return Err(Error::Length);
    }
    if bytes[..4] != NTH16.to_le_bytes() {
        return Err(Error::Signature);
    }
    let mut used = vec![false; bytes.len()];
    claim(&mut used, 0, HEADER)?;
    let mut next = word(bytes, 10);
    let mut datagrams = Vec::new();
    if next == 0 {
        return Err(Error::Length);
    }
    while next != 0 {
        // All wire offsets and sizes are u16, sums fit on ARMv7.
        let head = bytes.get(next..next + 8).ok_or(Error::Length)?;
        let len = word(head, 4);
        if len < 16 || len % 4 != 0 {
            return Err(Error::Length);
        }
        claim(&mut used, next, len)?;
        let crc = if head[..4] == NDP16_CRC.to_le_bytes() {
            true
        } else if head[..4] == NDP16.to_le_bytes() {
            false
        } else {
            return Err(Error::Signature);
        };
        let table = &bytes[next + 8..next + len];
        if table[table.len() - 4..] != [0; 4] {
            return Err(Error::Terminator);
        }
        for entry in table[..table.len() - 4].chunks_exact(4) {
            let start = word(entry, 0);
            let size = word(entry, 2);
            if start == 0 || size == 0 {
                return Err(Error::Terminator);
            }
            claim(&mut used, start, size)?;
            let mut frame = &bytes[start..start + size];
            if crc {
                if size <= 4 {
                    return Err(Error::Length);
                }
                let (body, check) = frame.split_at(size - 4);
                if check != crc32(body).to_le_bytes() {
                    return Err(Error::Crc);
                }
                frame = body;
            }
            datagrams.push(frame);
        }
        next = word(head, 6);
    }
    Ok(Block { sequence: word(bytes, 6) as u16, datagrams })
}

fn put(out: &mut [u8], offset: usize, value: usize) -> Result<(), Error> {
    let val = u16::try_from(value).map_err(|_| Error::Length)?;
    out[offset..offset + 2].copy_from_slice(&val.to_le_bytes());
    Ok(())
}

pub fn encode(sequence: u16, frames: &[&[u8]], crc: bool) -> Result<Vec<u8>, Error> {
    if frames.is_empty() || frames.len() > (LIMIT - HEADER - 12) / 4 {
        return Err(Error::Length);
    }
    let table_len = 12 + frames.len() * 4;
    let mut out = vec![0; HEADER + table_len];
    out[..4].copy_from_slice(&NTH16.to_le_bytes());
    put(&mut out, 4, HEADER)?;
    put(&mut out, 6, sequence as usize)?;
    put(&mut out, 10, HEADER)?;
    let signature = if crc { NDP16_CRC } else { NDP16 };
    out[12..16].copy_from_slice(&signature.to_le_bytes());
    put(&mut out, 16, table_len)?;
    for (i, frame) in frames.iter().enumerate() {
        if frame.is_empty() || frame.len() > LIMIT {
            return Err(Error::Length);
        }
        let start = (out.len() + 3) & !3;
        let size = frame.len() + if crc { 4 } else { 0 };
        if start + size > LIMIT {
            return Err(Error::Length);
        }
        put(&mut out, 20 + i * 4, start)?;
        put(&mut out, 22 + i * 4, size)?;
        out.resize(start, 0);
        out.extend_from_slice(frame);
        if crc {
            out.extend_from_slice(&crc32(frame).to_le_bytes());
        }
    }
    let total = out.len();
    put(&mut out, 8, total)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let frames: &[&[u8]] = &[b"one", b"second"];
        for crc in [false, true] {
            let bytes = encode(65535, frames, crc).unwrap();
            let block = parse(&bytes).unwrap();
            assert_eq!(block.sequence, 65535);
            assert_eq!(block.datagrams.as_slice(), frames);
        }
    }

    #[test]
    fn wire_layout() {
        let b = encode(1, &[b"x"], false).unwrap();
        assert_eq!(b, b"NCMH\x0c\0\x01\0\x1d\0\x0c\0NCM0\x10\0\0\0\x1c\0\x01\0\0\0\0\0x".to_vec());
    }

    #[test]
    fn crc_vector_and_corruption() {
        let mut b = encode(0, &[b"123456789"], true).unwrap();
        assert_eq!(&b[37..], &0xcbf43926u32.to_le_bytes());
        b[28] ^= 1;
        assert_eq!(parse(&b), Err(Error::Crc));
    }

    #[test]
    fn every_truncation() {
        let mut b = encode(0, &[b"abcd", b"efgh"], false).unwrap();
        for n in 0..b.len() {
            if n >= HEADER {
                put(&mut b, 8, n).unwrap();
            }
            assert!(parse(&b[..n]).is_err());
        }
    }

    #[test]
    fn malformed_fields() {
        let good = encode(0, &[b"abcd"], false).unwrap();
        for (at, value) in [(0,0),(4,11),(8,31),(10,0),(10,13),(10,65535),
            (12,0),(16,12),(16,17),(16,65532),(18,12),(20,16),(20,29),
            (20,65532),(22,65535),(22,0),(24,1),(26,1)] {
            let mut b = good.clone();
            put(&mut b, at, value).unwrap();
            assert!(parse(&b).is_err(), "at {at} value {value}");
        }
    }

    #[test]
    fn chained_tables_and_aliases() {
        let mut b = encode(0, &[b"abcd"], false).unwrap();
        b.extend_from_within(12..32);
        put(&mut b, 8, 52).unwrap();
        put(&mut b, 18, 32).unwrap();
        assert_eq!(parse(&b), Err(Error::Overlap));
        put(&mut b, 40, 48).unwrap();
        assert_eq!(parse(&b).unwrap().datagrams.len(), 2);
        put(&mut b, 38, 12).unwrap();
        assert_eq!(parse(&b), Err(Error::Overlap));
    }

    #[test]
    fn size_limits() {
        assert!(encode(0, &[], false).is_err());
        assert!(encode(0, &[b""], false).is_err());
        let data = vec![0; LIMIT - 28];
        let full = encode(0, &[&data], false).unwrap();
        assert_eq!(parse(&full).unwrap().datagrams[0].len(), data.len());
        assert!(encode(0, &[&data], true).is_err());
        assert!(encode(0, &vec![&data[..1]; 16384], false).is_err());
        assert!(parse(&vec![0; LIMIT + 1]).is_err());
    }

    #[test]
    fn padding() {
        for (len, mps, expected) in [(0,64,0),(64,64,65),(513,512,513),
            (1024,512,1025),(64,0,64),(usize::MAX,1,usize::MAX)] {
            assert_eq!(pad_avoid_zlp(len,mps), expected);
        }
    }
}
