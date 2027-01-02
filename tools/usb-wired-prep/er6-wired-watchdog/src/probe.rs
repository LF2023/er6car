use std::{fs, io, path::Path};

pub const TARGET: &str = "wwan0";

pub fn guard(name: &str) -> io::Result<()> {
    match name {
        "usb0" | "lo" | "eth0" | "wlan0" => Err(io::ErrorKind::PermissionDenied.into()),
        TARGET => Ok(()),
        _ => Err(io::ErrorKind::PermissionDenied.into()),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    pub up: bool,
    pub carrier: bool,
    pub rx: u64,
    pub tx: u64,
    pub errors: u64,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

pub fn read(root: &Path) -> io::Result<Sample> {
    let dir = root.join(TARGET);
    read_fields(|key| fs::read_to_string(dir.join(key)))
}

fn read_fields(field: impl Fn(&str) -> io::Result<String>) -> io::Result<Sample> {
    let counter = |key: &str| -> io::Result<u64> {
        field(key)?.trim().parse().map_err(|_| invalid())
    };
    Ok(Sample {
        up: match field("operstate")?.trim() {
            "up" => true,
            "unknown" | "notpresent" | "down" | "lowerlayerdown" | "testing" | "dormant" => false,
            _ => return Err(invalid()),
        },
        carrier: match field("carrier")?.trim() {
            "1" => true,
            "0" => false,
            _ => return Err(invalid()),
        },
        rx: counter("statistics/rx_bytes")?,
        tx: counter("statistics/tx_bytes")?,
        errors: counter("statistics/rx_errors")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn refuses_usb0() { assert!(guard("usb0").is_err()); }
    #[test]
    fn refuses_wifi() { assert!(guard("wlan0").is_err()); }
    #[test]
    fn refuses_loopback() { assert!(guard("lo").is_err()); }
    #[test]
    fn refuses_ethernet() { assert!(guard("eth0").is_err()); }
    #[test]
    fn exact_name_only() {
        assert!(guard(TARGET).is_ok());
        for name in ["", "WWAN0", "wwan0 ", "../wwan0", "wwan1", "wwan0/../usb0"] {
            assert!(guard(name).is_err());
        }
    }

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
    }

    #[test]
    fn only_five_fields_requested() {
        let keys = std::cell::RefCell::new(Vec::new());
        read_fields(|key| {
            keys.borrow_mut().push(key.to_owned());
            Ok(if key == "operstate" { "up" } else { "1" }.to_owned())
        }).unwrap();
        assert_eq!(keys.into_inner(), [
            "operstate", "carrier", "statistics/rx_bytes",
            "statistics/tx_bytes", "statistics/rx_errors",
        ]);
    }

    #[test]
    fn sysfs_allowlist_and_privacy() {
        let path = std::env::current_dir().unwrap().join(format!(".fixture-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let fixture = Fixture(path);
        let dir = fixture.0.join(TARGET);
        fs::create_dir_all(dir.join("statistics")).unwrap();
        for (key, value) in [
            ("operstate", "up\n"), ("carrier", "1\n"),
            ("statistics/rx_bytes", "4294967297\n"), ("statistics/tx_bytes", "42"),
            ("statistics/rx_errors", "7"),
        ] {
            fs::write(dir.join(key), value).unwrap();
        }
        // A forbidden read would fail even if the caller never printed its result.
        for key in ["address", "serial"] {
            fs::create_dir(dir.join(key)).unwrap();
        }
        let sample = read(&fixture.0).unwrap();
        assert_eq!(sample, Sample { up: true, carrier: true, rx: 4294967297, tx: 42, errors: 7 });
        for key in ["address", "serial"] {
            fs::remove_dir(dir.join(key)).unwrap();
            fs::write(dir.join(key), "PRIVATE_SENTINEL").unwrap();
        }
        let mut monitor = crate::health::Monitor::default();
        let plan = monitor.tick(0, read(&fixture.0).ok(), None);
        let mut log = crate::journal::Journal::default();
        log.push(0, plan, false);
        assert!(!log.json().contains("PRIVATE_SENTINEL"));
        fs::write(dir.join("carrier"), "2").unwrap();
        assert!(read(&fixture.0).is_err());
        fs::write(dir.join("carrier"), "0").unwrap();
        fs::write(dir.join("statistics/rx_bytes"), "-1").unwrap();
        assert!(read(&fixture.0).is_err());
        drop(fixture);
        assert!(!dir.exists());
    }
}
