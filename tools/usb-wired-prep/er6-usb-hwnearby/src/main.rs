use er6_usb_hwnearby::{
    to_hex, HwNearbyPacket, MAX_PAYLOAD_BYTES, USB_INDEX_HWNEARBY, USB_REQ_HWNEARBY,
    USB_REQ_TYPE_VENDOR_OUT, USB_VALUE_HWNEARBY,
};
use std::{collections::BTreeMap, env, net::Ipv4Addr, process::ExitCode};

const HELP: &str = "er6-usb-hwnearby (offline, provisional NCM tags, no USB I/O)
  --build-ncm --model-id HEX --sub-model-id HEX --ip 192.168.66.100 --port 50000 --name ER6Car
  --decode-hex HEX
  --help | --version
Use synthetic IDs and names only. Build output includes --dry-run.";

fn parse_hex(hex: &str) -> Result<Vec<u8>, String> {
    if hex.len() > 2 * MAX_PAYLOAD_BYTES {
        return Err("payload exceeds 512 bytes".into());
    }
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected an even, nonzero number of ASCII hex digits".into());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| "invalid hex".into()))
        .collect()
}

fn build(args: &[&str]) -> Result<String, String> {
    const KEYS: [&str; 5] = ["--model-id", "--sub-model-id", "--ip", "--port", "--name"];
    let mut fields = BTreeMap::new();
    for pair in args.chunks(2) {
        if pair.len() != 2 || pair[1].starts_with("--") {
            return Err("missing option value".into());
        }
        if !KEYS.contains(&pair[0]) {
            return Err("unknown build option".into());
        }
        if fields.insert(pair[0], pair[1]).is_some() {
            return Err("duplicate build option".into());
        }
    }
    for key in KEYS {
        if !fields.contains_key(key) {
            return Err(format!("missing {key}"));
        }
    }
    let ip = fields["--ip"].parse::<Ipv4Addr>().map_err(|_| "invalid IPv4 address")?;
    let port = fields["--port"].parse::<u16>().map_err(|_| "invalid port")?;
    let packet = HwNearbyPacket::for_ncm(
        fields["--model-id"], fields["--sub-model-id"], ip.octets(), port, fields["--name"],
    )?;
    let hex = to_hex(&packet.encode()?);
    Ok(format!(
        "er6-usb-probe --trigger --dry-run --req-type 0x{USB_REQ_TYPE_VENDOR_OUT:02X} \
         --request 0x{USB_REQ_HWNEARBY:02X} --value 0x{USB_VALUE_HWNEARBY:04X} \
         --index 0x{USB_INDEX_HWNEARBY:04X} --payload-hex {hex}"
    ))
}

fn run(args: &[&str]) -> Result<String, String> {
    match args {
        ["--help"] => Ok(HELP.into()),
        ["--version"] => Ok(format!("er6-usb-hwnearby {}", env!("CARGO_PKG_VERSION"))),
        ["--build-ncm", rest @ ..] => build(rest),
        ["--decode-hex", hex] => Ok(HwNearbyPacket::decode(&parse_hex(hex)?)?.to_string()),
        _ => Err("invalid arguments, see --help".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let strings: Option<Vec<_>> = args.iter().map(|arg| arg.to_str()).collect();
    match strings.ok_or_else(|| "invalid argument encoding".to_owned()).and_then(|v| run(&v)) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARGS: [&str; 11] = [
        "--build-ncm", "--model-id", "AB", "--sub-model-id", "01",
        "--ip", "192.168.66.100", "--port", "50000", "--name", "ER6Car",
    ];
    const HEX: &str = "68776e656172627900280101000101024142020230310304c0a842640402c3500506455236436172";

    #[test]
    fn exact_probe_line() {
        assert_eq!(run(&ARGS).unwrap(), format!(
            "er6-usb-probe --trigger --dry-run --req-type 0x40 --request 0x34 --value 0x0000 --index 0x00A0 --payload-hex {HEX}"
        ));
    }

    #[test]
    fn decode_hides_values() {
        let text = run(&["--decode-hex", &HEX.to_ascii_uppercase()]).unwrap();
        assert!(text.contains("total_length=40"));
        assert!(text.contains("tag=0x05 length=6"));
        assert!(!text.contains("ER6Car"));
    }

    #[test]
    fn rejects_invalid_hex() {
        for hex in ["", "abc", "GG", "é", &"00".repeat(513)] {
            assert!(run(&["--decode-hex", hex]).is_err());
        }
    }

    #[test]
    fn rejects_missing_duplicate_and_unknown_options() {
        assert!(run(&ARGS[..9]).is_err());
        assert!(run(&ARGS[..10]).is_err());
        for key in ["--ip", "--serial", "--mac", "--decode-hex"] {
            let mut args = ARGS;
            args[9] = key;
            assert!(run(&args).is_err());
        }
    }

    #[test]
    fn rejects_invalid_ip_and_port() {
        for (index, bad) in [(6, "localhost"), (8, "65536"), (8, "0")] {
            let mut args = ARGS;
            args[index] = bad;
            assert!(run(&args).is_err());
        }
    }

    #[test]
    fn standalone_modes() {
        assert!(run(&["--help"]).unwrap().contains("--build-ncm"));
        assert!(run(&["--version"]).unwrap().contains(env!("CARGO_PKG_VERSION")));
        assert!(run(&[]).is_err());
        assert!(run(&["--decode-hex", HEX, "--help"]).is_err());
    }
}
