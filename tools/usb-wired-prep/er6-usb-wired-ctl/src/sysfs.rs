use std::fs;
use std::io;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phone {
    pub path: String,
    pub bus: u16,
    pub dev: u16,
    pub vid: u16,
    pub pid: u16,
    pub ncm: bool,
    pub iface: Option<String>,
}

pub fn allowed(vid: u16) -> bool {
    matches!(vid, 0x12d1 | 0x339b)
}

pub fn safe_iface(s: &str) -> bool {
    (1..=15).contains(&s.len()) && s != "usb0" && s != "lo"
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn number(s: &str) -> Option<u16> {
    let value = s.parse::<u16>().ok()?;
    (value > 0 && value.to_string() == s).then_some(value)
}

fn port_bus(s: &str) -> Option<u16> {
    if s == "5-1" || s.starts_with("5-1.") {
        return None;
    }
    let (bus, ports) = s.split_once('-')?;
    if !ports.split('.').all(|p| number(p).is_some()) {
        return None;
    }
    number(bus).filter(|&b| b <= 999)
}

impl Phone {
    pub fn eligible(&self) -> bool {
        allowed(self.vid) && port_bus(&self.path) == Some(self.bus)
            && (1..=127).contains(&self.dev)
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "inconsistent sysfs")
}

fn hex(dir: &Path, key: &str) -> io::Result<u16> {
    let text = fs::read_to_string(dir.join(key))?;
    let s = text.trim();
    if s.len() != 4 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    u16::from_str_radix(s, 16).map_err(|_| invalid())
}

fn decimal(dir: &Path, key: &str) -> io::Result<u16> {
    number(fs::read_to_string(dir.join(key))?.trim()).ok_or_else(invalid)
}

fn ncm_driver(dir: &Path) -> io::Result<bool> {
    match fs::read_link(dir.join("driver")) {
        Ok(p) => Ok(p.file_name() == Some("cdc_ncm".as_ref())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn scan(root: &Path) -> io::Result<Vec<Phone>> {
    let usb = root.join("bus/usb/devices");
    let net = root.join("class/net");
    let mut phones = Vec::new();
    for entry in fs::read_dir(usb)? {
        let entry = entry?;
        let path = entry.file_name().to_string_lossy().into_owned();
        if port_bus(&path).is_none() {
            continue;
        }
        let dir = entry.path();
        let vid = hex(&dir, "idVendor")?;
        if !allowed(vid) {
            continue;
        }
        let mut phone = Phone {
            path, vid,
            pid: hex(&dir, "idProduct")?,
            bus: decimal(&dir, "busnum")?,
            dev: decimal(&dir, "devnum")?,
            ncm: false,
            iface: None,
        };
        if !phone.eligible() {
            return Err(invalid());
        }
        let owner = dir.canonicalize()?;
        if owner.file_name() != Some(phone.path.as_ref()) {
            return Err(invalid());
        }
        let prefix = format!("{}:", phone.path);
        // Suppress EP0 even if the driver has not yet registered its netdev.
        for child in fs::read_dir(&owner)? {
            let child = child?;
            if child.file_name().to_string_lossy().starts_with(&prefix)
                && ncm_driver(&child.path())? {
                phone.ncm = true;
            }
        }
        for link in fs::read_dir(&net)? {
            let link = link?;
            let name = link.file_name().to_string_lossy().into_owned();
            if !safe_iface(&name) {
                continue;
            }
            let intf = match link.path().join("device").canonicalize() {
                Ok(p) => p,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            if intf.parent() != Some(owner.as_path())
                || !intf.file_name().unwrap_or_default().to_string_lossy().starts_with(&prefix)
                || !ncm_driver(&intf)? {
                continue;
            }
            phone.ncm = true;
            if phone.iface.as_ref().map_or(true, |old| name == "wwan0" || (old != "wwan0" && name < *old)) {
                phone.iface = Some(name);
            }
        }
        phones.push(phone);
    }
    phones.sort_by_key(|p| (p.bus, p.dev));
    if phones.windows(2).any(|w| (w[0].bus, w[0].dev) == (w[1].bus, w[1].dev)) {
        return Err(invalid());
    }
    Ok(phones)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::current_dir().unwrap().join(format!(
                ".sysfs-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&path).unwrap();
            let f = Self(path);
            fs::create_dir_all(f.0.join("class/net")).unwrap();
            fs::create_dir_all(f.0.join("bus/usb/devices")).unwrap();
            f
        }

        fn device(&self, port: &str, vid: &str) -> PathBuf {
            let dir = self.0.join("bus/usb/devices").join(port);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("idVendor"), vid).unwrap();
            fs::write(dir.join("idProduct"), "902d").unwrap();
            fs::write(dir.join("busnum"), &port[..1]).unwrap();
            fs::write(dir.join("devnum"), "7\n").unwrap();
            fs::create_dir(dir.join("serial")).unwrap();
            dir
        }

        fn bind(&self, dir: &Path, iface: &str, driver: &str) {
            let port = dir.file_name().unwrap().to_str().unwrap();
            let intf = dir.join(format!("{port}:1.0"));
            fs::create_dir(&intf).unwrap();
            symlink(self.0.join(driver), intf.join("driver")).unwrap();
            let net = self.0.join("class/net").join(iface);
            fs::create_dir(&net).unwrap();
            symlink(intf, net.join("device")).unwrap();
            fs::create_dir(net.join("address")).unwrap();
        }
    }

    #[test]
    fn excludes_tbox_before_attributes() {
        let f = Fixture::new();
        fs::create_dir(f.0.join("bus/usb/devices/5-1")).unwrap();
        f.device("2-3", "05c6");
        f.device("3-1", "1d6b");
        assert!(scan(&f.0).unwrap().is_empty());
    }

    #[test]
    fn matches_owner_and_driver() {
        let f = Fixture::new();
        f.bind(&f.device("2-1.2", "339B"), "ncm1", "cdc_ncm");
        f.bind(&f.device("3-1", "12d1"), "wwan0", "cdc_ether");
        let p = scan(&f.0).unwrap();
        assert_eq!(p[0].iface.as_deref(), Some("ncm1"));
        assert!(!p[1].ncm);
        assert!(!format!("{p:?}").contains("serial"));
    }

    #[test]
    fn foreign_wwan() {
        let f = Fixture::new();
        f.device("1-2", "12d1");
        f.bind(&f.device("2-3", "05c6"), "wwan0", "cdc_ncm");
        assert!(!scan(&f.0).unwrap()[0].ncm);
    }

    #[test]
    fn excludes_usb0() {
        let f = Fixture::new();
        f.bind(&f.device("1-2", "12d1"), "usb0", "cdc_ncm");
        let p = scan(&f.0).unwrap();
        assert!(p[0].ncm && p[0].iface.is_none());
    }

    #[test]
    fn malformed_snapshot_fails_closed() {
        let f = Fixture::new();
        let d = f.device("1-2", "12d1");
        fs::write(d.join("busnum"), "5").unwrap();
        assert!(scan(&f.0).is_err());
    }
}
