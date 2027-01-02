use crate::sha256::sha256;
use std::fmt;

pub const IP: &str = "192.168.66.100";
pub const MASK: &str = "255.255.255.0";

pub struct Packet(Vec<u8>);

impl fmt::Debug for Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Packet").field("len", &self.0.len()).finish()
    }
}

pub fn model_id(s: &str) -> Option<[u8; 4]> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(u32::from_str_radix(s, 16).ok()?.to_be_bytes())
}

fn mac_bytes(s: &str) -> Option<[u8; 6]> {
    let s = s.trim_end_matches(['\r', '\n']);
    if s.len() != 17 {
        return None;
    }
    let mut parts = s.split(':');
    let mut mac = [0; 6];
    for byte in &mut mac {
        let part = parts.next()?;
        if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        *byte = u8::from_str_radix(part, 16).ok()?;
    }
    (parts.next().is_none() && mac != [0; 6] && mac != [255; 6]).then_some(mac)
}

pub fn valid_name(name: &str) -> bool {
    // Fixed header, TLV framing and all fixed fields occupy 93 bytes.
    (1..=163).contains(&name.len()) && !name.trim().is_empty()
        && !name.chars().any(char::is_control)
}

impl Packet {
    pub fn build(model: [u8; 4], mac: &str, name: &str, port: u16) -> Option<Self> {
        if port == 0 || !valid_name(name) {
            return None;
        }
        let raw = mac_bytes(mac)?;
        let mut hex = [0; 20];
        let digits = b"0123456789ABCDEF";
        for (pair, byte) in hex.chunks_exact_mut(2).zip(model.into_iter().chain(raw)) {
            pair[0] = digits[(byte >> 4) as usize];
            pair[1] = digits[(byte & 15) as usize];
        }
        let digest = sha256(&hex);
        let port_bytes = u32::from(port).to_le_bytes();
        let fields: [&[u8]; 8] = [
            &[1], &model[..3], &model[3..], &digest, &raw,
            name.as_bytes(), IP.as_bytes(), &port_bytes,
        ];
        let mut data = Vec::with_capacity(256);
        data.extend_from_slice(b"hwnearby");
        for word in [0u16, 1, 0x0100, 1] {
            data.extend_from_slice(&word.to_le_bytes());
        }
        for (tag, value) in fields.iter().enumerate() {
            data.extend_from_slice(&[tag as u8, value.len() as u8]);
            data.extend_from_slice(value);
        }
        let len = data.len();
        if len > 256 {
            return None;
        }
        data[8..10].copy_from_slice(&(len as u16).to_le_bytes());
        Some(Self(data))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: &str = "02:03:04:05:06:07";

    #[test]
    fn golden_packet() {
        let p = Packet::build(model_id("00041400").unwrap(), MAC, "ER6Car", 4005).unwrap();
        let expected: [u8; 99] = [
            104,119,110,101,97,114,98,121,99,0,1,0,0,1,1,0,
            0,1,1, 1,3,0,4,20, 2,1,0, 3,32,
            0x3f,0x83,0xde,0x2e,0xb7,0x7c,0x9d,0x8a,0x7b,0xdd,0x7c,0x09,0x0b,0x5a,0x80,0xae,
            0xab,0xf1,0xa3,0xa5,0x35,0xa0,0x05,0xd5,0xfd,0xd2,0x3f,0x9b,0xe1,0xdd,0xc2,0x6f,
            4,6,2,3,4,5,6,7, 5,6,69,82,54,67,97,114,
            6,14,49,57,50,46,49,54,56,46,54,54,46,49,48,48,
            7,4,0xa5,0x0f,0,0,
        ];
        assert_eq!(p.bytes(), expected);
    }

    #[test]
    fn redacted() {
        let p = Packet::build([0; 4], MAC, "ER6Car", 1).unwrap();
        assert_eq!(format!("{p:?}"), "Packet { len: 99 }");
    }

    #[test]
    fn uppercase_hash_input() {
        let p = Packet::build(model_id("abcdef01").unwrap(), "ab:cd:ef:12:34:56\n", "a", 1).unwrap();
        assert_eq!(&p.bytes()[29..61], &sha256(b"ABCDEF01ABCDEF123456"));
    }

    #[test]
    fn invalid_mac() {
        for s in ["", "00:00:00:00:00:00", "ff:ff:ff:ff:ff:ff", "+1:23:45:67:89:ab", "020304050607"] {
            assert!(Packet::build([1; 4], s, "a", 1).is_none());
        }
    }

    #[test]
    fn lengths() {
        assert_eq!(Packet::build([1; 4], MAC, &"x".repeat(163), 1).unwrap().bytes().len(), 256);
        for name in ["", " \t", "a\0b", &"x".repeat(164)] {
            assert!(Packet::build([1; 4], MAC, name, 1).is_none());
        }
        assert!(Packet::build([1; 4], MAC, "a", 0).is_none());
    }
}
