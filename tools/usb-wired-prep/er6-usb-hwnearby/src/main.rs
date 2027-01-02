use er6_usb_hwnearby::{
    to_hex, Endian, HwNearbyPacket, MAX_PAYLOAD_BYTES, USB_INDEX_HWNEARBY, USB_REQ_HWNEARBY,
    USB_REQ_TYPE_VENDOR_OUT, USB_VALUE_HWNEARBY,
};
use std::{
    collections::BTreeMap, env, fs::File, io::{BufRead, BufReader}, process::ExitCode,
};

const HELP: &str = "er6-usb-hwnearby (offline, no USB I/O)
  --build-ncm --model-id 00041400 --bt-mac-file PATH --ip 192.168.66.100 --port 50000 --name ER6Car
              [--endian be|le] [--mode 1|2|3] [--raw-hex]
  --decode-hex HEX [--endian be|le]
  --help | --version
Defaults: BE, mode 1 (NCM), dry-run command. Both build outputs contain MAC and DeviceID.";

fn parse_hex(hex: &str) -> Result<Vec<u8>, String> {
    if hex.len() > 2 * MAX_PAYLOAD_BYTES {
        return Err("payload exceeds 256 bytes".into());
    }
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected an even, nonzero number of ASCII hex digits".into());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| "invalid hex".into()))
        .collect()
}

fn parse_endian(value: &str) -> Result<Endian, String> {
    match value {
        "be" => Ok(Endian::Be),
        "le" => Ok(Endian::Le),
        _ => Err("expected be or le".into()),
    }
}

fn read_mac(reader: impl BufRead) -> Result<String, String> {
    let mut in_adapter = false;
    for line in reader.lines() {
        let line = line.map_err(|_| "cannot read Bluetooth address")?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("BD Address:") {
            return rest.split_whitespace().next().map(str::to_owned)
                .ok_or_else(|| "missing Bluetooth address".into());
        }
        // A full hciconfig listing starts with e.g. "hci0: Type: Primary ...".
        if let Some((prefix, _)) = line.split_once(':') {
            if let Some(index) = prefix.strip_prefix("hci") {
                if !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()) {
                    if in_adapter {
                        break;
                    }
                    in_adapter = true;
                    continue;
                }
            }
        }
        if !in_adapter {
            return Ok(line.to_owned());
        }
    }
    Err("missing Bluetooth address".into())
}

fn build(args: &[&str], load: impl FnOnce(&str) -> Result<String, String>) -> Result<String, String> {
    const KEYS: [&str; 5] = ["--model-id", "--bt-mac-file", "--ip", "--port", "--name"];
    let mut fields = BTreeMap::new();
    let mut raw = false;
    let mut iter = args.iter().copied();
    while let Some(key) = iter.next() {
        if key == "--raw-hex" && !raw {
            raw = true;
            continue;
        }
        if !KEYS.contains(&key) && !matches!(key, "--mode" | "--endian") {
            return Err("unknown or repeated build option".into());
        }
        let value = iter.next().filter(|s| !s.starts_with("--")).ok_or("missing option value")?;
        if fields.insert(key, value).is_some() {
            return Err("duplicate build option".into());
        }
    }
    for key in KEYS {
        if !fields.contains_key(key) {
            return Err(format!("missing {key}"));
        }
    }
    let endian = parse_endian(fields.get("--endian").copied().unwrap_or("be"))?;
    let mode = match fields.get("--mode").copied().unwrap_or("1") {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        _ => return Err("expected mode 1, 2 or 3".into()),
    };
    let port = fields["--port"].parse::<u32>().map_err(|_| "invalid port")?;
    let mac = load(fields["--bt-mac-file"])?;
    let packet = HwNearbyPacket::build(
        fields["--model-id"], &mac, fields["--ip"], port, fields["--name"], mode, endian,
    )?;
    let hex = to_hex(&packet.encode()?);
    if raw {
        return Ok(hex);
    }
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
        ["--build-ncm", rest @ ..] => build(rest, |path| {
            let file = File::open(path).map_err(|_| "cannot open Bluetooth address file")?;
            read_mac(BufReader::new(file))
        }),
        ["--decode-hex", hex, rest @ ..] => {
            let endian = match rest {
                [] => Endian::Be,
                ["--endian", value] => parse_endian(value)?,
                _ => return Err("invalid decode options".into()),
            };
            Ok(HwNearbyPacket::decode_with_endian(&parse_hex(hex)?, endian)?.to_string())
        }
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

    const ARGS: [&str; 10] = [
        "--model-id", "00041400", "--bt-mac-file", "fixture",
        "--ip", "192.168.66.100", "--port", "50000", "--name", "ER6Car",
    ];

    fn fixture(path: &str) -> Result<String, String> {
        assert_eq!(path, "fixture");
        read_mac(&b"\n AA:BB:CC:DD:EE:FF\r\nignored\n"[..])
    }

    #[test]
    fn address_sources() {
        let expected = fixture("fixture").unwrap();
        assert_eq!(expected, "AA:BB:CC:DD:EE:FF");
        for text in [
            "BD Address: AA:BB:CC:DD:EE:FF  ACL MTU: 1021:8",
            "hci0: Type: Primary Bus: USB\n\tBD Address: AA:BB:CC:DD:EE:FF\n",
        ] {
            assert_eq!(read_mac(text.as_bytes()).unwrap(), expected);
        }
        assert!(read_mac(&b" \n"[..]).is_err());
        assert!(read_mac(&b"hci0: Type: Primary\nhci1: Type: Primary\n"[..]).is_err());
    }

    #[test]
    fn raw_and_probe_line() {
        let mut args = ARGS.to_vec();
        args.push("--raw-hex");
        let hex = build(&args, fixture).unwrap();
        assert_eq!(hex.len(), 198);
        assert_eq!(hex, to_hex(&HwNearbyPacket::decode(&parse_hex(&hex).unwrap()).unwrap().encode().unwrap()));
        assert_eq!(build(&ARGS, fixture).unwrap(), format!(
            "er6-usb-probe --trigger --dry-run --req-type 0x40 --request 0x34 --value 0x0000 --index 0x00A0 --payload-hex {hex}"
        ));
    }

    #[test]
    fn decode_metadata_only_both_orders() {
        for endian in ["be", "le"] {
            let mut args = ARGS.to_vec();
            args.extend(["--raw-hex", "--mode", "3", "--endian", endian]);
            let hex = build(&args, fixture).unwrap();
            assert_eq!(&hex[32..38], "000103");
            let text = run(&["--decode-hex", &hex, "--endian", endian]).unwrap();
            assert_eq!(text, concat!(
                "magic=hwnearby total_length=99 msg_type=0x0001 version=0x0100 subtype=0x0001",
                "\n  tag=0x00 length=1\n  tag=0x01 length=3\n  tag=0x02 length=1",
                "\n  tag=0x03 length=32\n  tag=0x04 length=6\n  tag=0x05 length=6",
                "\n  tag=0x06 length=14\n  tag=0x07 length=4"
            ));
            if endian == "be" {
                assert_eq!(run(&["--decode-hex", &hex.to_ascii_uppercase()]).unwrap(), text);
            }
        }
    }

    #[test]
    fn invalid_options() {
        assert!(build(&ARGS[..8], fixture).is_err());
        for extra in [
            ["--ip", "bad"], ["--mac", "bad"], ["--endian", "bad"],
            ["--mode", "4"], ["--raw-hex", "--raw-hex"],
        ] {
            let mut args = ARGS.to_vec();
            args.extend(extra);
            assert!(build(&args, fixture).is_err());
        }
        assert!(run(&["--decode-hex", "00", "--raw-hex"]).is_err());
    }

    #[test]
    fn rejects_invalid_hex() {
        for hex in ["", "abc", "GG", "é", &"00".repeat(257)] {
            assert!(parse_hex(hex).is_err());
        }
    }

    #[test]
    fn standalone_modes() {
        assert!(run(&["--help"]).unwrap().contains("--build-ncm"));
        assert!(run(&["--version"]).unwrap().contains(env!("CARGO_PKG_VERSION")));
        assert!(run(&[]).is_err());
    }
}
