//! Read only vendor IDs and, for vendor 1314, product IDs in trusted sysfs.

use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dongle {
    pub vid: u16,
    pub pid: u16,
}

fn read_id(path: &Path, attribute: &str) -> Option<u16> {
    let file = path.join(attribute);
    if !file.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let raw = fs::read_to_string(file).ok()?;
    let id = raw.trim_end_matches('\n');
    if id.len() != 4 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(id, 16).ok()
}

/// Accept USB device directory links as used by /sys/bus/usb/devices.
/// Ignore incomplete or disappearing entries. Never open a USB device node.
pub fn scan_carplay_dongles(usb_dir: &Path) -> io::Result<Vec<Dongle>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(usb_dir)? {
        let path = entry?.path();
        let vid = match read_id(&path, "idVendor") {
            // Exclude the entire T-Box vendor (including 05c6:902d), hubs and HiCar.
            Some(0x05c6 | 0x1d6b | 0x12d1 | 0x339b) => continue,
            Some(0x1314) => 0x1314,
            _ => continue,
        };
        if let Some(pid @ (0x1520 | 0x1521)) = read_id(&path, "idProduct") {
            found.push(Dongle { vid, pid });
        }
    }
    found.sort_unstable();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!(".usb-test-{}-{id}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn add(&self, name: &str, vendor: &str, product: &str) {
            let dir = self.0.join(name);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("idVendor"), format!("{vendor}\n")).unwrap();
            fs::write(dir.join("idProduct"), format!("{product}\n")).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn mixed_bus_excludes_protected_devices_and_private_fields() {
        let fixture = Fixture::new();
        fixture.add("1-1", "1314", "1520");
        fixture.add("1-2", "05c6", "902d");
        fixture.add("1-3", "12d1", "107e");
        fixture.add("1-4", "339B", "1521");
        fixture.add("usb1", "1d6b", "0002");
        fs::write(fixture.0.join("1-1/serial"), "PRIVATE_MARKER").unwrap();
        let result = scan_carplay_dongles(&fixture.0).unwrap();
        assert_eq!(result, vec![Dongle { vid: 0x1314, pid: 0x1520 }]);
        assert!(!format!("{result:?}").contains("PRIVATE_MARKER"));
        let path = fixture.0.clone();
        drop(fixture);
        assert!(!path.exists());
    }

    #[test]
    fn sorted_allowlist_preserves_duplicate_devices() {
        let fixture = Fixture::new();
        fixture.add("a", "1314", "1521");
        fixture.add("b", "1314", "1520");
        fixture.add("c", "1314", "1522");
        fixture.add("d", "1314", "1521");
        fixture.add("e", "abcd", "1520");
        let devices = scan_carplay_dongles(&fixture.0).unwrap();
        let ids: Vec<_> = devices.iter().map(|d| d.pid).collect();
        assert_eq!(ids, vec![0x1520, 0x1521, 0x1521]);
    }

    #[test]
    fn malformed_and_incomplete_entries_are_skipped() {
        let fixture = Fixture::new();
        fixture.add("a", "1314", "1520extra");
        fixture.add("b", "01314", "1520");
        fixture.add("c", "1314", "+520");
        fs::create_dir(fixture.0.join("empty")).unwrap();
        assert!(scan_carplay_dongles(&fixture.0).unwrap().is_empty());
    }

    #[test]
    fn missing_bus_returns_error() {
        let fixture = Fixture::new();
        assert!(scan_carplay_dongles(&fixture.0.join("missing")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn accepts_device_links_but_skips_attribute_links() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        fixture.add("real", "1314", "1521");
        let bus = fixture.0.join("bus");
        fs::create_dir(&bus).unwrap();
        symlink(fixture.0.join("real"), bus.join("1-1")).unwrap();
        let other = bus.join("1-2");
        fs::create_dir(&other).unwrap();
        symlink(fixture.0.join("real/idVendor"), other.join("idVendor")).unwrap();
        fs::write(other.join("idProduct"), "1520").unwrap();
        let devices = scan_carplay_dongles(&bus).unwrap();
        assert_eq!(devices, vec![Dongle { vid: 0x1314, pid: 0x1521 }]);
    }
}
