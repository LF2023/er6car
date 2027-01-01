//! Offline hwnearby packet codec. The NCM tag assignments are local conventions.

use std::fmt::{self, Write};

pub const USB_REQ_TYPE_VENDOR_OUT: u8 = 0x40;
pub const USB_REQ_HWNEARBY: u8 = 0x34;
pub const USB_VALUE_HWNEARBY: u16 = 0x0000;
pub const USB_INDEX_HWNEARBY: u16 = 0x00A0;
pub const MAGIC: &[u8; 8] = b"hwnearby";
pub const VERSION_1_0: u16 = 0x0100;
pub const MAX_PAYLOAD_BYTES: usize = 512;
pub const HEADER_LEN: usize = 14;

// Provisional, not verified against a phone.
pub const TAG_MODEL: u8 = 1;
pub const TAG_SUB_MODEL: u8 = 2;
pub const TAG_IP: u8 = 3;
pub const TAG_PORT: u8 = 4;
pub const TAG_NAME: u8 = 5;

#[derive(Clone, PartialEq, Eq)]
pub struct TlvEntry {
    pub tag: u8,
    pub value: Vec<u8>,
}

impl TlvEntry {
    pub fn new(tag: u8, value: Vec<u8>) -> Result<Self, String> {
        checked_len(value.len())?;
        Ok(Self { tag, value })
    }
}

impl fmt::Display for TlvEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tag=0x{:02X} length={}", self.tag, self.value.len())
    }
}

impl fmt::Debug for TlvEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

fn checked_len(len: usize) -> Result<u8, String> {
    u8::try_from(len).map_err(|_| "TLV value exceeds 255 bytes".to_owned())
}

pub fn encode_tlvs(entries: &[TlvEntry]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for entry in entries {
        out.extend_from_slice(&[entry.tag, checked_len(entry.value.len())?]);
        out.extend_from_slice(&entry.value);
    }
    Ok(out)
}

pub fn decode_tlvs(mut bytes: &[u8]) -> Result<Vec<TlvEntry>, String> {
    let mut entries = Vec::new();
    while !bytes.is_empty() {
        if bytes.len() < 2 {
            return Err("truncated TLV header".into());
        }
        let end = 2 + usize::from(bytes[1]);
        if end > bytes.len() {
            return Err("truncated TLV value".into());
        }
        entries.push(TlvEntry {
            tag: bytes[0],
            value: bytes[2..end].to_vec(),
        });
        bytes = &bytes[end..];
    }
    Ok(entries)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HwNearbyPacket {
    pub msg_type: u8,
    pub version: u16,
    pub subtype: u8,
    tlvs: Vec<TlvEntry>,
}

impl HwNearbyPacket {
    pub fn for_ncm(
        model_id: &str,
        sub_model_id: &str,
        local_ip: [u8; 4],
        port: u16,
        device_name: &str,
    ) -> Result<Self, String> {
        if model_id.is_empty() || model_id.len() > 16 || !is_hex(model_id) {
            return Err("model ID must contain 1 to 16 ASCII hex digits".into());
        }
        if sub_model_id.len() > 8 || !is_hex(sub_model_id) {
            return Err("sub-model ID must contain at most 8 ASCII hex digits".into());
        }
        if !matches!(local_ip, [192, 168, 66, 1..=254]) {
            return Err("IP must be in 192.168.66.1 through 192.168.66.254".into());
        }
        if port == 0 {
            return Err("port must be nonzero".into());
        }
        if device_name.len() > 32 || !device_name.bytes().all(|b| (32..=126).contains(&b)) {
            return Err("name must be at most 32 printable ASCII bytes".into());
        }
        if looks_like_identifier(device_name) {
            return Err("use a generic device name without MAC or serial identifiers".into());
        }
        Ok(Self {
            msg_type: 1,
            version: VERSION_1_0,
            subtype: 1,
            tlvs: vec![
                TlvEntry::new(TAG_MODEL, model_id.as_bytes().to_vec())?,
                TlvEntry::new(TAG_SUB_MODEL, sub_model_id.as_bytes().to_vec())?,
                TlvEntry::new(TAG_IP, local_ip.to_vec())?,
                TlvEntry::new(TAG_PORT, port.to_be_bytes().to_vec())?,
                TlvEntry::new(TAG_NAME, device_name.as_bytes().to_vec())?,
            ],
        })
    }

    pub fn tlvs(&self) -> &[TlvEntry] {
        &self.tlvs
    }

    /// Explicit opt-in. Formatting hides values, but encoded bytes contain them.
    pub fn add_redacted_tlv(&mut self, tag: u8, value: Vec<u8>) -> Result<(), String> {
        if matches!(tag, TAG_MODEL | TAG_SUB_MODEL | TAG_IP | TAG_PORT | TAG_NAME)
            || self.tlvs.iter().any(|entry| entry.tag == tag)
        {
            return Err("reserved or duplicate TLV tag".into());
        }
        let entry = TlvEntry::new(tag, value)?;
        if self.total_len() + 2 + entry.value.len() > MAX_PAYLOAD_BYTES {
            return Err("payload exceeds 512 bytes".into());
        }
        self.tlvs.push(entry);
        Ok(())
    }

    fn total_len(&self) -> usize {
        HEADER_LEN + self.tlvs.iter().map(|e| 2 + e.value.len()).sum::<usize>()
    }

    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let len = self.total_len();
        if len > MAX_PAYLOAD_BYTES {
            return Err("payload exceeds 512 bytes".into());
        }
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(len as u16).to_be_bytes());
        out.push(self.msg_type);
        out.extend_from_slice(&self.version.to_be_bytes());
        out.push(self.subtype);
        out.extend_from_slice(&encode_tlvs(&self.tlvs)?);
        Ok(out)
    }

    /// Structural decoder. Preserve unknown message types, versions and tags.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEADER_LEN {
            return Err("truncated hwnearby header".into());
        }
        if bytes.len() > MAX_PAYLOAD_BYTES {
            return Err("payload exceeds 512 bytes".into());
        }
        if !bytes.starts_with(MAGIC) {
            return Err("invalid hwnearby magic".into());
        }
        if usize::from(u16::from_be_bytes([bytes[8], bytes[9]])) != bytes.len() {
            return Err("total length mismatch".into());
        }
        Ok(Self {
            msg_type: bytes[10],
            version: u16::from_be_bytes([bytes[11], bytes[12]]),
            subtype: bytes[13],
            tlvs: decode_tlvs(&bytes[HEADER_LEN..])?,
        })
    }
}

impl fmt::Display for HwNearbyPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "magic=hwnearby total_length={} msg_type=0x{:02X} version=0x{:04X} subtype=0x{:02X}",
            self.total_len(), self.msg_type, self.version, self.subtype
        )?;
        for entry in &self.tlvs {
            write!(f, "\n  {entry}")?;
        }
        Ok(())
    }
}

fn is_hex(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn looks_like_identifier(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let compact = upper.replace([':', '-', '.', ' '], "");
    compact.as_bytes().windows(12).any(|w| w.iter().all(u8::is_ascii_hexdigit))
        || ["SN:", "SN=", "S/N", "SERIAL"].iter().any(|p| upper.contains(*p))
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut out, "{byte:02x}").expect("writing to String cannot fail");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const IP: [u8; 4] = [192, 168, 66, 100];

    fn sample() -> HwNearbyPacket {
        HwNearbyPacket::for_ncm("AB", "01", IP, 50000, "ER6Car").unwrap()
    }

    #[test]
    fn round_trip() {
        let packet = sample();
        let bytes = packet.encode().unwrap();
        assert_eq!(&bytes[..14], b"hwnearby\x00\x28\x01\x01\x00\x01");
        assert_eq!(HwNearbyPacket::decode(&bytes).unwrap(), packet);
    }

    #[test]
    fn wrong_magic() {
        let mut bytes = sample().encode().unwrap();
        bytes[0] ^= 1;
        assert!(HwNearbyPacket::decode(&bytes).is_err());
    }

    #[test]
    fn truncated_headers() {
        let bytes = sample().encode().unwrap();
        for n in 0..HEADER_LEN {
            assert!(HwNearbyPacket::decode(&bytes[..n]).is_err());
        }
    }

    #[test]
    fn length_mismatch() {
        let mut bytes = sample().encode().unwrap();
        for n in [39, 41] {
            bytes[9] = n;
            assert!(HwNearbyPacket::decode(&bytes).is_err());
        }
    }

    #[test]
    fn packet_size_limit() {
        let mut packet = sample();
        packet.add_redacted_tlv(6, vec![0; 255]).unwrap();
        packet.add_redacted_tlv(7, vec![0; 213]).unwrap();
        let mut bytes = packet.encode().unwrap();
        assert_eq!(bytes.len(), 512);
        assert_eq!(HwNearbyPacket::decode(&bytes).unwrap(), packet);
        assert!(packet.add_redacted_tlv(8, vec![]).is_err());
        packet.tlvs.last_mut().unwrap().value.push(0);
        assert!(packet.encode().is_err());
        bytes[9] = 1;
        bytes[298] = 214;
        bytes.push(0);
        assert!(HwNearbyPacket::decode(&bytes).is_err());
    }

    #[test]
    fn tlv_boundaries_and_repeated_tags() {
        let entries = [
            TlvEntry::new(1, vec![]).unwrap(),
            TlvEntry::new(1, vec![255; 255]).unwrap(),
        ];
        let bytes = encode_tlvs(&entries).unwrap();
        assert_eq!(&bytes[..4], &[1, 0, 1, 255]);
        assert_eq!(decode_tlvs(&bytes).unwrap(), entries);
        assert!(TlvEntry::new(1, vec![0; 256]).is_err());
        assert!(encode_tlvs(&[TlvEntry { tag: 1, value: vec![0; 256] }]).is_err());
    }

    #[test]
    fn truncated_tlvs() {
        assert!(decode_tlvs(&[1]).is_err());
        assert!(decode_tlvs(&[1, 2, 0]).is_err());
        let mut bytes = sample().encode().unwrap();
        bytes[15] = 255;
        assert!(HwNearbyPacket::decode(&bytes).is_err());
    }

    #[test]
    fn model_bounds() {
        for model in ["", "G", "123456789abcdef01", "é"] {
            assert!(HwNearbyPacket::for_ncm(model, "", IP, 1, "Car").is_err());
        }
        for sub in ["123456789", "X"] {
            assert!(HwNearbyPacket::for_ncm("A", sub, IP, 1, "Car").is_err());
        }
        assert!(HwNearbyPacket::for_ncm("0123456789abcdef", "12345678", IP, 1, "Car").is_ok());
    }

    #[test]
    fn subnet_and_host_bounds() {
        for ip in [[192, 168, 66, 0], [192, 168, 66, 255], [192, 168, 65, 1], [8, 8, 8, 8]] {
            assert!(HwNearbyPacket::for_ncm("A", "", ip, 1, "Car").is_err());
        }
        for host in [1, 254] {
            assert!(HwNearbyPacket::for_ncm("A", "", [192, 168, 66, host], 65535, "Car").is_ok());
        }
    }

    #[test]
    fn zero_port() {
        assert!(HwNearbyPacket::for_ncm("A", "", IP, 0, "Car").is_err());
    }

    #[test]
    fn printable_name_bounds() {
        for name in ["车", "a\n", "\x7f", &"A".repeat(33)] {
            assert!(HwNearbyPacket::for_ncm("A", "", IP, 1, name).is_err());
        }
        assert!(HwNearbyPacket::for_ncm("A", "", IP, 1, &"~".repeat(32)).is_ok());
    }

    #[test]
    fn reject_identifier_names() {
        for name in ["02:00:00:00:00:01", "Car-02:00:00:00:00:01", "020000000001", "SN:example"] {
            assert!(HwNearbyPacket::for_ncm("A", "", IP, 1, name).is_err());
        }
    }

    #[test]
    fn redacted_extension() {
        let mut packet = sample();
        let secret = b"02:00:00:00:00:01".to_vec();
        assert!(packet.add_redacted_tlv(TAG_IP, secret.clone()).is_err());
        packet.add_redacted_tlv(0x80, secret.clone()).unwrap();
        assert!(packet.add_redacted_tlv(0x80, vec![]).is_err());
        let decoded = HwNearbyPacket::decode(&packet.encode().unwrap()).unwrap();
        assert_eq!(decoded.tlvs().last().unwrap().value, secret);
        let output = format!("{decoded} {decoded:?}");
        assert!(!output.contains("02:00"));
        assert!(!output.contains("48, 50, 58"));
        assert!(!output.contains(&to_hex(&secret)));
    }
}
