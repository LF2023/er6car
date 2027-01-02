use std::io::{self, Read, Write};

pub const MAX_PAYLOAD: usize = 1 << 20;
const META: usize = 12;

pub fn send(out: &mut impl Write, seq: u32, timestamp: u64, payload: &[u8]) -> io::Result<()> {
    if !(1..=MAX_PAYLOAD).contains(&payload.len()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut header = [0; 16];
    header[..4].copy_from_slice(&((META + payload.len()) as u32).to_be_bytes());
    header[4..8].copy_from_slice(&seq.to_be_bytes());
    header[8..].copy_from_slice(&timestamp.to_be_bytes());
    out.write_all(&header)?;
    out.write_all(payload)
}

// Only EOF before a new prefix is a clean disconnect.
pub fn receive(input: &mut impl Read, payload: &mut Vec<u8>) -> io::Result<Option<(u32, u64)>> {
    let mut prefix = [0; 4];
    match input.read_exact(&mut prefix[..1]) {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        result => result?,
    }
    input.read_exact(&mut prefix[1..])?;
    let len = u32::from_be_bytes(prefix) as usize;
    if !(META + 1..=META + MAX_PAYLOAD).contains(&len) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut seq = [0; 4];
    let mut time = [0; 8];
    input.read_exact(&mut seq)?;
    input.read_exact(&mut time)?;
    payload.resize(len - META, 0);
    input.read_exact(payload)?;
    Ok(Some((u32::from_be_bytes(seq), u64::from_be_bytes(time))))
}
#[cfg(test)]
mod tests;
