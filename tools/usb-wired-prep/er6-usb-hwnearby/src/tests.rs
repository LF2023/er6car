use super::*;

const IP: &str = "192.168.66.100";
const MODEL: &str = "00041400";
const MAC: &str = "AA:BB:CC:DD:EE:FF";

fn sample() -> HwNearbyPacket {
    HwNearbyPacket::for_ncm(MODEL, MAC, IP, 50000, "ER6Car").unwrap()
}

#[test]
fn exact_be_packet() {
    let packet = sample();
    let bytes = packet.encode().unwrap();
    assert_eq!(bytes.len(), 99);
    assert_eq!(to_hex(&bytes), concat!(
        "68776e65617262790063000101000001",
        "000101", "0103000414", "020100",
        "032080c1a5f8bbf4a4dfd8840fa6a90125b8c1af6b6305a6705f09c0b39bae143ea2",
        "0406aabbccddeeff", "0506455236436172",
        "060e3139322e3136382e36362e313030", "07040000c350"
    ));
    let decoded = HwNearbyPacket::decode(&bytes).unwrap();
    assert_eq!(decoded, packet);
    assert_eq!(decoded.port(), 50000);
}

#[test]
fn little_endian_round_trip() {
    let packet = HwNearbyPacket::build(MODEL, MAC, IP, 50000, "ER6Car", 1, Endian::Le).unwrap();
    let bytes = packet.encode().unwrap();
    assert_eq!(&bytes[8..16], &[99, 0, 1, 0, 0, 1, 1, 0]);
    assert_eq!(&bytes[16..95], &sample().encode().unwrap()[16..95]);
    assert_eq!(&bytes[95..], &[0x50, 0xc3, 0, 0]);
    let decoded = HwNearbyPacket::decode_with_endian(&bytes, Endian::Le).unwrap();
    assert_eq!(decoded, packet);
    assert_eq!(decoded.port(), 50000);
    assert!(HwNearbyPacket::decode(&bytes).is_err());
}

#[test]
fn full_width_fields() {
    let mut p = HwNearbyPacket::for_ncm(MODEL, MAC, IP, 0x12345678, "Car").unwrap();
    p.msg_type = 0xabcd;
    p.subtype = 0x4321;
    let bytes = p.encode().unwrap();
    assert!(bytes.ends_with(&[0x12, 0x34, 0x56, 0x78]));
    assert_eq!(HwNearbyPacket::decode(&bytes).unwrap(), p);
}

#[test]
fn normalized_identity_and_submodel() {
    let a = HwNearbyPacket::for_ncm("aBcD01fE", "aa:bb:cc:dd:ee:ff", IP, 1, "X").unwrap();
    let b = HwNearbyPacket::for_ncm("ABCD01FE", MAC, IP, 1, "X").unwrap();
    assert_eq!(a, b);
    assert_eq!(a.tlvs()[1].value, [0xab, 0xcd, 1]);
    assert_eq!(a.tlvs()[2].value, [0xfe]);
    assert_eq!(a.tlvs()[3].value, sha256::sha256(b"ABCD01FEAABBCCDDEEFF"));
}

#[test]
fn mode_bounds() {
    for mode in [0, 1, 2, 3, 4, 255] {
        let p = HwNearbyPacket::build(MODEL, MAC, IP, 1, "X", mode, Endian::Be);
        assert_eq!(p.is_ok(), (1..=3).contains(&mode));
        if let Ok(p) = p {
            assert_eq!(p.tlvs()[0].value, [mode]);
        }
    }
}

#[test]
fn model_bounds() {
    for model in ["", "0004140", "000414000", "0004140G", "é041400", "+0041400"] {
        assert!(HwNearbyPacket::for_ncm(model, MAC, IP, 1, "X").is_err());
    }
}

#[test]
fn mac_bounds() {
    for mac in ["", "AABBCCDDEEFF", "AA:BB:CC:DD:EE", "AA:BB:CC:DD:EE:FF:00",
                "A:BB:CC:DD:EE:FF", "GG:BB:CC:DD:EE:FF", "+1:BB:CC:DD:EE:FF"] {
        assert!(HwNearbyPacket::for_ncm(MODEL, mac, IP, 1, "X").is_err());
    }
}

#[test]
fn subnet_and_host_bounds() {
    for host in 100..=255 {
        let ip = format!("192.168.66.{host}");
        assert!(HwNearbyPacket::for_ncm(MODEL, MAC, &ip, 1, "X").is_ok());
    }
    for ip in ["192.168.66.99", "192.168.66.099", "192.168.66.256", "192.168.66.1a0",
               "192.168.65.100", "192.168.66.1000"] {
        assert!(HwNearbyPacket::for_ncm(MODEL, MAC, ip, 1, "X").is_err());
    }
}

#[test]
fn zero_port() {
    assert!(HwNearbyPacket::for_ncm(MODEL, MAC, IP, 0, "X").is_err());
}

#[test]
fn name_bounds() {
    for name in ["", "车", &"A".repeat(33)] {
        assert!(HwNearbyPacket::for_ncm(MODEL, MAC, IP, 1, name).is_err());
    }
    assert!(HwNearbyPacket::for_ncm(MODEL, MAC, IP, 1, &"A".repeat(32)).is_ok());
}

#[test]
fn packet_size_limit() {
    let mut p = sample();
    p.tlvs[5].value.resize(164, 0);
    assert!(p.encode().is_err());
    let mut bytes = sample().encode().unwrap();
    bytes.resize(257, 0);
    bytes[8..10].copy_from_slice(&257u16.to_be_bytes());
    assert!(HwNearbyPacket::decode(&bytes).is_err());
}

#[test]
fn malformed_headers() {
    let mut bytes = sample().encode().unwrap();
    for n in 0..HEADER_LEN {
        assert!(HwNearbyPacket::decode(&bytes[..n]).is_err());
    }
    bytes[9] = 98;
    assert!(HwNearbyPacket::decode(&bytes).is_err());
    bytes[9] = 99;
    bytes[0] ^= 1;
    assert!(HwNearbyPacket::decode(&bytes).is_err());
}

#[test]
fn invalid_tags_lengths_and_values() {
    for (offset, value) in [(16, 1), (17, 255), (18, 4), (19, 0), (28, 31), (61, 9), (79, 0)] {
        let mut bytes = sample().encode().unwrap();
        bytes[offset] = value;
        assert!(HwNearbyPacket::decode(&bytes).is_err());
    }
    let mut bytes = sample().encode().unwrap();
    bytes[95..].fill(0);
    assert!(HwNearbyPacket::decode(&bytes).is_err());
}

#[test]
fn incomplete_or_extra_tlvs() {
    let bytes = sample().encode().unwrap();
    for n in HEADER_LEN..bytes.len() {
        let mut partial = bytes[..n].to_vec();
        partial[9] = n as u8;
        assert!(HwNearbyPacket::decode(&partial).is_err());
    }
    let mut extra = bytes;
    extra.extend_from_slice(&[8, 0]);
    extra[9] = 101;
    assert!(HwNearbyPacket::decode(&extra).is_err());
}

#[test]
fn formatting_hides_values() {
    let p = sample();
    let output = format!("{p} {p:?} {p:#?} {:?}", p.tlvs());
    assert!(!output.contains(MAC));
    for entry in &p.tlvs()[3..=4] {
        let hex = to_hex(&entry.value);
        assert!(!output.contains(&hex));
        assert!(!output.contains(&hex.to_ascii_uppercase()));
        assert!(!output.contains(&format!("{:?}", entry.value)));
        assert_eq!(format!("{entry:?}"), format!("tag=0x{:02X} length={}", entry.tag, entry.value.len()));
    }
}
