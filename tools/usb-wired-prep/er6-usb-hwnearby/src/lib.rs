//! Offline HiCarNearbyHead and ordered eight-tag packet codec.
mod sha256;

use std::fmt::{self, Write};

pub const USB_REQ_TYPE_VENDOR_OUT: u8 = 0x40;
pub const USB_REQ_HWNEARBY: u8 = 0x34;
pub const USB_VALUE_HWNEARBY: u16 = 0x0000;
pub const USB_INDEX_HWNEARBY: u16 = 0x00A0;
pub const MAGIC: &[u8; 8] = b"hwnearby";
pub const VERSION_1_0: u16 = 0x0100;
pub const MAX_PAYLOAD_BYTES: usize = 256;
pub const HEADER_LEN: usize = 16;

pub const TAG_MODE: u8 = 0;
pub const TAG_MODEL: u8 = 1;
pub const TAG_SUB_MODEL: u8 = 2;
pub const TAG_DEVICE_ID: u8 = 3;
pub const TAG_BT_MAC: u8 = 4;
pub const TAG_NAME: u8 = 5;
pub const TAG_IP: u8 = 6;
pub const TAG_PORT: u8 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Endian {
    #[default]
    Be,
    Le,
}

impl Endian {
    fn write_u16(self, n: u16) -> [u8; 2] {
        match self {
            Self::Be => n.to_be_bytes(),
            Self::Le => n.to_le_bytes(),
        }
    }

    fn read_u16(self, bytes: [u8; 2]) -> u16 {
        match self {
            Self::Be => u16::from_be_bytes(bytes),
            Self::Le => u16::from_le_bytes(bytes),
        }
    }
}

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

fn parse_octet(s: &str) -> Option<u8> {
    if s.len() != 2 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u8::from_str_radix(s, 16).ok()
}

fn parse_mac(mac: &str) -> Result<[u8; 6], String> {
    let mut parts = mac.split(':');
    let mut bytes = [0; 6];
    for byte in &mut bytes {
        *byte = parts.next().and_then(parse_octet).ok_or("invalid Bluetooth MAC")?;
    }
    if parts.next().is_some() {
        return Err("invalid Bluetooth MAC".into());
    }
    Ok(bytes)
}

fn validate(entries: &[TlvEntry]) -> Result<(), String> {
    let lengths = [1, 3, 1, 32, 6, 0, 14, 4];
    if entries.len() != lengths.len() {
        return Err("expected eight TLVs".into());
    }
    for (i, entry) in entries.iter().enumerate() {
        if entry.tag as usize != i || (entry.tag != TAG_NAME && entry.value.len() != lengths[i]) {
            return Err("invalid TLV order or length".into());
        }
    }
    if !(1..=3).contains(&entries[TAG_MODE as usize].value[0]) {
        return Err("mode must be 1, 2 or 3".into());
    }
    let name = &entries[TAG_NAME as usize].value;
    if !(1..=32).contains(&name.len()) || !name.is_ascii() {
        return Err("name must contain 1 to 32 ASCII bytes".into());
    }
    let ip = &entries[TAG_IP as usize].value;
    if !ip.starts_with(b"192.168.66.") || !ip[11..].iter().all(u8::is_ascii_digit)
        || &ip[11..] < &b"100"[..] || &ip[11..] > &b"255"[..]
    {
        return Err("IP must be 192.168.66.100 through 192.168.66.255".into());
    }
    if entries[TAG_PORT as usize].value == [0; 4] {
        return Err("port must be nonzero".into());
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HwNearbyPacket {
    pub msg_type: u16,
    pub version: u16,
    pub subtype: u16,
    endian: Endian,
    tlvs: Vec<TlvEntry>,
}

impl HwNearbyPacket {
    pub fn for_ncm(
        model_id: &str, mac: &str, ip: &str, port: u32, name: &str,
    ) -> Result<Self, String> {
        Self::build(model_id, mac, ip, port, name, 1, Endian::Be)
    }

    pub fn build(
        model_id: &str, mac: &str, ip: &str, port: u32, name: &str, mode: u8, endian: Endian,
    ) -> Result<Self, String> {
        if model_id.len() != 8 || !model_id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("model ID must contain eight ASCII hex digits".into());
        }
        let mut model = [0; 4];
        for (i, byte) in model.iter_mut().enumerate() {
            *byte = parse_octet(&model_id[2 * i..2 * i + 2]).ok_or("invalid model ID")?;
        }
        let address = parse_mac(mac)?;
        let input = format!("{}{}", model_id, to_hex(&address)).to_ascii_uppercase();
        let device_id = sha256::sha256(input.as_bytes());
        let port_bytes = match endian {
            Endian::Be => port.to_be_bytes(),
            Endian::Le => port.to_le_bytes(),
        };
        let tlvs = vec![
            TlvEntry::new(TAG_MODE, vec![mode])?,
            TlvEntry::new(TAG_MODEL, model[..3].to_vec())?,
            TlvEntry::new(TAG_SUB_MODEL, vec![model[3]])?,
            TlvEntry::new(TAG_DEVICE_ID, device_id.to_vec())?,
            TlvEntry::new(TAG_BT_MAC, address.to_vec())?,
            TlvEntry::new(TAG_NAME, name.as_bytes().to_vec())?,
            TlvEntry::new(TAG_IP, ip.as_bytes().to_vec())?,
            TlvEntry::new(TAG_PORT, port_bytes.to_vec())?,
        ];
        validate(&tlvs)?;
        Ok(Self { msg_type: 1, version: VERSION_1_0, subtype: 1, endian, tlvs })
    }

    pub fn tlvs(&self) -> &[TlvEntry] {
        &self.tlvs
    }

    pub fn port(&self) -> u32 {
        let bytes = self.tlvs[TAG_PORT as usize].value.as_slice().try_into().unwrap();
        match self.endian {
            Endian::Be => u32::from_be_bytes(bytes),
            Endian::Le => u32::from_le_bytes(bytes),
        }
    }

    fn total_len(&self) -> usize {
        HEADER_LEN + self.tlvs.iter().map(|e| 2 + e.value.len()).sum::<usize>()
    }

    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let len = self.total_len();
        if len > MAX_PAYLOAD_BYTES {
            return Err("payload exceeds 256 bytes".into());
        }
        validate(&self.tlvs)?;
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(MAGIC);
        for n in [len as u16, self.msg_type, self.version, self.subtype] {
            out.extend_from_slice(&self.endian.write_u16(n));
        }
        out.extend_from_slice(&encode_tlvs(&self.tlvs)?);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        Self::decode_with_endian(bytes, Endian::Be)
    }

    pub fn decode_with_endian(bytes: &[u8], endian: Endian) -> Result<Self, String> {
        if bytes.len() < HEADER_LEN || bytes.len() > MAX_PAYLOAD_BYTES {
            return Err("packet length outside 16..=256".into());
        }
        if !bytes.starts_with(MAGIC) {
            return Err("invalid hwnearby magic".into());
        }
        let read = |i: usize| endian.read_u16([bytes[i], bytes[i + 1]]);
        if usize::from(read(8)) != bytes.len() {
            return Err("total length mismatch".into());
        }
        let tlvs = decode_tlvs(&bytes[HEADER_LEN..])?;
        validate(&tlvs)?;
        Ok(Self {
            msg_type: read(10),
            version: read(12),
            subtype: read(14),
            endian,
            tlvs,
        })
    }
}

impl fmt::Display for HwNearbyPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "magic=hwnearby total_length={} msg_type=0x{:04X} version=0x{:04X} subtype=0x{:04X}",
            self.total_len(), self.msg_type, self.version, self.subtype
        )?;
        for entry in &self.tlvs {
            write!(f, "\n  {entry}")?;
        }
        Ok(())
    }
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut out, "{byte:02x}").expect("writing to String cannot fail");
    }
    out
}

#[cfg(test)]
mod tests;
