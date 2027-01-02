//! Local fixture encoding. The reference suite delegates binary primitives to its codec.
pub const LIMIT: usize = 256;
pub const LINK: &[u8] = &[1, 1, 2, 3, 1, 0x41, 5, 1, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packet {
    Link,
    Request(u8),
    Reply(u8),
}

fn port(biz: u8) -> Option<u16> {
    match biz {
        19 => Some(32003),
        20 => Some(32001),
        _ => None,
    }
}

impl Packet {
    // kind, flags, u16 BE payload length. TLV uses one-byte tag and length.
    pub fn encode(self) -> Option<Vec<u8>> {
        let mut frame = vec![4, 0, 0, 0];
        match self {
            Self::Link => {
                frame[0] = 0;
                frame.extend_from_slice(LINK);
            }
            Self::Request(biz) | Self::Reply(biz) => {
                let [hi, lo] = port(biz)?.to_be_bytes();
                if matches!(self, Self::Reply(_)) {
                    frame.extend_from_slice(&[4, 7, 0, hi, lo]);
                } else {
                    frame.extend_from_slice(&[3, 4]);
                }
                frame.extend_from_slice(&[6, biz, 0, 1]);
            }
        }
        frame[3] = (frame.len() - 4) as u8;
        Some(frame)
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if !(4..=LIMIT).contains(&bytes.len()) || bytes[1] != 0
            || u16::from_be_bytes([bytes[2], bytes[3]]) as usize != bytes.len() - 4
        {
            return None;
        }
        match (bytes[0], &bytes[4..]) {
            (0, body) if body == LINK => Some(Self::Link),
            (4, [3, 4, 6, b, 0, 1]) if port(*b).is_some() => Some(Self::Request(*b)),
            (4, [4, 7, 0, h, l, 6, b, 0, 1])
                if port(*b) == Some(u16::from_be_bytes([*h, *l])) => Some(Self::Reply(*b)),
            _ => None,
        }
    }
}

pub const VALID: [Packet; 5] = [
    Packet::Link, Packet::Request(19), Packet::Reply(19),
    Packet::Request(20), Packet::Reply(20),
];

pub fn corpus() -> Vec<Vec<u8>> {
    let mut cases = vec![vec![0; LIMIT + 1]];
    for packet in VALID {
        let frame = packet.encode().unwrap();
        for i in 0..frame.len() {
            cases.push(frame[..i].to_vec());
            let mut changed = frame.clone();
            changed[i] ^= 0xff;
            cases.push(changed);
        }
        let mut extra = frame;
        extra.push(0);
        cases.push(extra);
    }
    cases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for p in VALID {
            assert_eq!(Packet::decode(&p.encode().unwrap()), Some(p));
        }
    }

    #[test]
    fn setup_bytes() {
        assert_eq!(Packet::Link.encode().unwrap(), [0,0,0,9,1,1,2,3,1,65,5,1,0]);
    }

    #[test]
    fn auth_port_and_echo() {
        assert_eq!(Packet::Reply(19).encode().unwrap(), [4,0,0,9,4,7,0,125,3,6,19,0,1]);
    }

    #[test]
    fn media_port_and_echo() {
        assert_eq!(Packet::Reply(20).encode().unwrap(), [4,0,0,9,4,7,0,125,1,6,20,0,1]);
    }

    #[test]
    fn unknown_business() {
        assert!(Packet::Request(21).encode().is_none());
        assert_eq!(Packet::decode(&[4,0,0,6,3,4,6,21,0,1]), None);
    }

    #[test]
    fn wrong_channel() {
        assert_eq!(Packet::decode(&[4,0,0,6,3,4,5,19,0,1]), None);
    }

    #[test]
    fn reject_all_mutations() {
        let cases = corpus();
        assert!(cases.len() > 100);
        for case in cases {
            assert_eq!(Packet::decode(&case), None, "{case:?}");
        }
    }

    #[test]
    fn exhaustive_declared_lengths() {
        let mut frame = Packet::Request(19).encode().unwrap();
        for n in 0..=u16::MAX {
            frame[2..4].copy_from_slice(&n.to_be_bytes());
            assert_eq!(Packet::decode(&frame).is_some(), n == 6);
        }
    }
}
