#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peer {
    Mate30Sim,
    Mate80Sim,
    Phone3Sim,
}

use Peer::*;

pub const PEERS: [Peer; 3] = [Mate30Sim, Mate80Sim, Phone3Sim];
pub const SCRIPT: [(Peer, bool, Option<Peer>); 7] = [
    (Mate30Sim, false, None),
    (Mate80Sim, false, None),
    (Phone3Sim, true, None),
    (Mate30Sim, true, Some(Mate30Sim)),
    (Mate80Sim, true, Some(Mate80Sim)),
    (Phone3Sim, true, Some(Mate80Sim)),
    (Mate30Sim, true, Some(Mate30Sim)),
];

impl Peer {
    pub fn mac(self) -> &'static str {
        match self {
            Mate30Sim => "02:00:00:00:00:01",
            Mate80Sim => "02:00:00:00:00:02",
            Phone3Sim => "02:00:00:00:00:03",
        }
    }
}

#[derive(Default)]
pub struct Radio {
    pub active: Option<Peer>,
}

impl Radio {
    pub fn visit(&mut self, mac: &str, select: bool) -> bool {
        let Some(peer) = [Mate30Sim, Mate80Sim].into_iter().find(|p| p.mac() == mac) else {
            return false;
        };
        if select { self.active = Some(peer); }
        true
    }
}

pub fn wired_payload() -> String {
    let identity = crate::quote(r#"{"deviceId": "synthetic-usb"}"#);
    format!(r#"{{"version": "A_0", "discover_type": 1, "oper_type": 1, "usb_connection": true, "data": {identity}}}"#)
}
pub const RESPONSE: &str = r#"{"operation":1,"data":{"deviceId":"synthetic-usb"}}"#;

// Restricted JSON grammar for the two fixtures. Match whole fields, in any order.
// Ignore JSON whitespace only between tokens, never inside strings or literals.
fn fields(input: &str, expected: &[&str]) -> bool {
    if input.len() > 2048 { return false; }
    let mut remaining = expected.to_vec();
    let mut rest = input;
    let mut token = |s: &str| {
        if let Some(tail) = rest.trim_start_matches(&[' ', '\t', '\r', '\n'][..]).strip_prefix(s) {
            rest = tail;
            true
        } else {
            false
        }
    };
    if !token("{") { return false; }
    while !remaining.is_empty() {
        let Some(i) = remaining.iter().position(|f| token(f.split_once(':').unwrap().0)) else {
            return false;
        };
        let value = remaining.swap_remove(i).split_once(':').unwrap().1;
        if !token(":") { return false; }
        if value == "identity" {
            if !token("{") || !token("\"deviceId\"") || !token(":")
                || !token("\"synthetic-usb\"") || !token("}") { return false; }
        } else if value == "encoded" {
            if !token(r#""{\"deviceId\": \"synthetic-usb\"}""#)
                && !token(r#""{\"deviceId\":\"synthetic-usb\"}""#) { return false; }
        } else if !token(value) { return false; }
        if !remaining.is_empty() && !token(",") { return false; }
    }
    token("}") && rest.trim_matches(&[' ', '\t', '\r', '\n'][..]).is_empty()
}

pub fn valid_usb(input: &str) -> bool {
    fields(input, &["\"version\":\"A_0\"", "\"discover_type\":1", "\"oper_type\":1",
        "\"usb_connection\":true", "\"data\":encoded"])
}

pub fn valid_response(input: &str) -> bool {
    fields(input, &["\"operation\":1", "\"data\":identity"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wired_envelope() {
        assert!(valid_usb(&wired_payload()));
        assert!(valid_usb(&wired_payload().replace(" ", "")));
    }

    #[test]
    fn boolean_required() {
        for bad in ["false", "1", "\"true\"", "t rue"] {
            assert!(!valid_usb(&wired_payload().replace("true", bad)));
        }
    }

    #[test]
    fn operation_required() {
        assert!(!valid_usb(&wired_payload().replace("oper_type\": 1", "oper_type\": 2")));
        assert!(!valid_response(&RESPONSE.replace('1', "2")));
    }

    #[test]
    fn exact_identity() {
        assert!(!valid_usb(&wired_payload().replace("synthetic", "unknown")));
        assert!(!valid_response(&RESPONSE.replace("usb", "other")));
    }

    #[test]
    fn response_order_and_spaces() {
        assert!(valid_response(RESPONSE));
        assert!(valid_response(r#" { "data": { "deviceId": "synthetic-usb" }, "operation": 1 } "#));
    }

    #[test]
    fn duplicate_or_trailing() {
        assert!(!valid_response(&RESPONSE.replacen('{', "{\"operation\":1,", 1)));
        assert!(!valid_response(&format!("{RESPONSE}x")));
    }

    #[test]
    fn switch_matrix() {
        let mut radio = Radio::default();
        for (p, select, expected) in SCRIPT {
            assert_eq!(radio.visit(p.mac(), select), p != Phone3Sim);
            assert_eq!(radio.active, expected);
        }
    }

    #[test]
    fn unknown_cannot_replace_active() {
        let mut radio = Radio::default();
        assert!(radio.visit(Mate80Sim.mac(), true));
        assert!(!radio.visit("", true));
        assert_eq!(radio.active, Some(Mate80Sim));
    }

    #[test]
    fn synthetic_only() {
        for (i, p) in PEERS.iter().enumerate() {
            assert_eq!(p.mac(), format!("02:00:00:00:00:0{}", i+1));
        }
    }
}
