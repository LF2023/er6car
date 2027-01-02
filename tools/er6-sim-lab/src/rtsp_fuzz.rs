const STATUS: &str = "RTSP/1.0 200 OK\r\n";
const MIC: &str = "ServiceID: mic1\r\nServiceType: 2\r\nDataSessionID: 8\r\n";
pub const CONTROL: &str = "SET_PARAMETER * DMSDP/1.0\r\nCSeq: 1\r\nCryptoVer: 1\r\nCryptoSwitch: 222\r\nCryptoAlg: null\r\n\r\n";
pub const SILENCE_MS: u32 = 9000;

pub fn response(next: bool, seq: u8) -> String {
    let repeat = if next { STATUS } else { "" };
    format!("{STATUS}{repeat}Date: \r\nServer: localhost\r\nCseq: {seq}\r\n\r\n")
}

pub fn mic(next: bool) -> Vec<String> {
    let first = if next {
        format!("SET_PARAMETER * DMSDP/1.0\r\nCSeq: 14\r\n{MIC}Simple: 1\r\nContent-Length: 28\r\n\r\nmsdp_trigger_method: OPTIONS")
    } else {
        format!("OPTIONS * DMSDP/1.0\r\nCSeq: 14\r\n{MIC}\r\n")
    };
    let mut steps = vec![
        first,
        format!("SETUP * DMSDP/1.0\r\nCSeq: 15\r\n{MIC}CryptoVer: 1\r\nCryptoSwitch: 222\r\nCryptoAlg: aes128-ctr\r\nTransport: RTP/AVP/UDP;unicast;client_port=43000--1\r\n\r\n"),
        format!("SET_PARAMETER * DMSDP/1.0\r\nCSeq: 16\r\n{MIC}AudioParameter: SampleRate=48000;Format=16;ChannelNum=2;Codec=0\r\n\r\n"),
    ];
    if !next {
        steps.push(format!("PLAY * DMSDP/1.0\r\nCSeq: 17\r\n{MIC}\r\n"));
    }
    steps
}

// Accept only the simulator's start lines and a single, bounded message.
pub fn sequence(raw: &str) -> Option<u8> {
    if raw.len() > 4096 || !raw.is_ascii() || raw.contains('\0') {
        return None;
    }
    let (head, body) = raw.split_once("\r\n\r\n")?;
    let mut lines = head.split("\r\n").peekable();
    match lines.next()? {
        "RTSP/1.0 200 OK" => {
            if lines.peek() == Some(&"RTSP/1.0 200 OK") {
                let _ = lines.next();
            }
        }
        "OPTIONS * DMSDP/1.0" | "SETUP * DMSDP/1.0" |
        "SET_PARAMETER * DMSDP/1.0" | "PLAY * DMSDP/1.0" => {}
        _ => return None,
    }
    let mut length = None;
    let mut seq = None;
    for line in lines {
        if line.bytes().any(|b| b.is_ascii_control()) {
            return None;
        }
        let (key, value) = line.split_once(':')?;
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return None;
        }
        let v = value.trim();
        if key.eq_ignore_ascii_case("CSeq") || key.eq_ignore_ascii_case("Content-Length") {
            if !v.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            if key.eq_ignore_ascii_case("CSeq") {
                if seq.replace(v.parse::<u8>().ok()?).is_some() {
                    return None;
                }
            } else if length.replace(v.parse::<usize>().ok()?).is_some() {
                return None;
            }
        }
    }
    if length.unwrap_or(0) != body.len() { return None; }
    seq
}

pub fn corpus() -> Vec<String> {
    let ok = response(true, 2);
    let trigger = mic(true).remove(0);
    vec![
        String::new(), ok[..ok.len()-1].into(), format!("{STATUS}{ok}"),
        ok.replace("Cseq: 2", "CSeq: -1"), ok.replace("Cseq: 2", "Cseq: 2\r\nCSeq: 2"),
        ok.replace("\r\n", "\n"), ok.replace("200 OK", "200\0OK"),
        trigger[..trigger.len()-1].into(), trigger.replace("28", "18446744073709551616"),
        trigger.replace("28", "28\r\nContent-Length: 28"), format!("{trigger}x"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mate30_four() {
        let steps = mic(false);
        let methods: Vec<_> = steps.iter().map(|s| s.split(' ').next().unwrap()).collect();
        assert_eq!(methods, ["OPTIONS", "SETUP", "SET_PARAMETER", "PLAY"]);
    }

    #[test]
    fn mate80_three() {
        let steps = mic(true);
        assert_eq!(steps.len(), 3);
        assert!(steps[0].ends_with("msdp_trigger_method: OPTIONS"));
        assert!(steps[1].contains("client_port=43000--1"));
        assert!(steps[2].contains("AudioParameter:"));
        assert!(!steps.join("").contains("PLAY"));
    }

    #[test]
    fn duplicate_status() {
        let raw = response(true, 2);
        assert_eq!(raw, "RTSP/1.0 200 OK\r\nRTSP/1.0 200 OK\r\nDate: \r\nServer: localhost\r\nCseq: 2\r\n\r\n");
        assert_eq!(sequence(&raw), Some(2));
    }

    #[test]
    fn single_status() {
        assert_eq!(response(false, 2).matches(STATUS).count(), 1);
        assert_eq!(sequence(&response(false, 2)), Some(2));
    }

    #[test]
    fn request_numbers() {
        assert_eq!(sequence(CONTROL), Some(1));
        for next in [true, false] {
            for (i, s) in mic(next).iter().enumerate() {
                assert_eq!(sequence(s), Some(14 + i as u8));
            }
        }
    }

    #[test]
    fn reject_bad_messages() {
        for bad in corpus() {
            assert_eq!(sequence(&bad), None, "{bad:?}");
        }
    }

    #[test]
    fn reject_every_truncated_trigger() {
        let msg = mic(true).remove(0);
        for i in 0..msg.len() {
            assert_eq!(sequence(&msg[..i]), None);
        }
    }
}
