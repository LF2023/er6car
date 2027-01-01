use std::{collections::HashSet, fs, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub struct UsbNetDevice {
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub operstate: String,
    pub carrier: bool,
    pub mtu: u32,
}

fn attr(dir: &Path, key: &str) -> Option<String> {
    let s = fs::read_to_string(dir.join(key)).ok()?.trim().to_owned();
    (!s.is_empty()).then_some(s)
}

/// Match canonical device paths against USB bus entries, never by name alone.
pub fn discover_usb_net_in(net_dir: &Path, usb_dir: &Path) -> Vec<UsbNetDevice> {
    let bus: HashSet<_> = fs::read_dir(usb_dir).into_iter().flatten().flatten()
        .filter_map(|e| e.path().canonicalize().ok()).collect();
    let mut found: Vec<_> = fs::read_dir(net_dir).into_iter().flatten().flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if !name.starts_with("usb") && !name.starts_with("eth") {
                return None;
            }
            let net = entry.path();
            let device = net.join("device").canonicalize().ok()?;
            // Only the USB device or its immediate interface, never an upstream hub.
            let usb = device.ancestors().take(2).find(|p| {
                bus.contains(*p) && (p.join("idVendor").exists() || p.join("idProduct").exists())
            })?;
            let hex = |key| u16::from_str_radix(&attr(usb, key)?, 16).ok();
            Some(UsbNetDevice {
                name,
                vendor_id: hex("idVendor")?,
                product_id: hex("idProduct")?,
                operstate: attr(&net, "operstate")?,
                carrier: match attr(&net, "carrier")?.as_str() {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                },
                mtu: attr(&net, "mtu")?.parse().ok()?,
            })
        }).collect();
    found.sort_by(|a,b| a.name.cmp(&b.name));
    found
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{os::unix::fs::symlink, path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};

    struct Tree(PathBuf);
    impl Drop for Tree {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    impl Tree {
        fn new() -> Self {
            static ID: AtomicUsize = AtomicUsize::new(0);
            let root = loop {
                let path = std::env::temp_dir().join(format!("ncm-{}-{}",
                    std::process::id(), ID.fetch_add(1, Ordering::Relaxed)));
                match fs::create_dir(&path) {
                    Ok(()) => break Self(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            };
            for dir in ["net", "bus", "devices/1-2/1-2:1.0"] {
                fs::create_dir_all(root.0.join(dir)).unwrap();
            }
            let dev = root.0.join("devices/1-2");
            symlink(&dev, root.0.join("bus/1-2")).unwrap();
            fs::write(dev.join("idVendor"), "12D1\n").unwrap();
            fs::write(dev.join("idProduct"), "000a").unwrap();
            root
        }
        fn add(&self, name: &str, path: &str) {
            let net = self.0.join("net").join(name);
            fs::create_dir(&net).unwrap();
            symlink(self.0.join(path), net.join("device")).unwrap();
            for (key,value) in [("carrier","1"),("operstate","up\n"),("mtu","1500")] {
                fs::write(net.join(key), value).unwrap();
            }
        }
        fn scan(&self) -> Vec<UsbNetDevice> {
            discover_usb_net_in(&self.0.join("net"), &self.0.join("bus"))
        }
    }

    #[test]
    fn real_style_symlinks() {
        let t = Tree::new();
        t.add("usb0", "devices/1-2/1-2:1.0");
        t.add("eth1", "devices/1-2");
        fs::write(t.0.join("net/usb0/carrier"), "0").unwrap();
        let list = t.scan();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], UsbNetDevice { name: "eth1".into(), vendor_id: 0x12d1,
            product_id: 10, operstate: "up".into(), carrier: true, mtu: 1500 });
        assert!(!list[1].carrier);
    }

    #[test]
    fn unrelated_and_broken() {
        let t = Tree::new();
        t.add("eth0", "net");
        t.add("usb1", "missing");
        t.add("wlan0", "devices/1-2");
        assert!(t.scan().is_empty());
    }

    #[test]
    fn invalid_metadata() {
        let t = Tree::new();
        t.add("eth2", "devices/1-2");
        t.add("usb0", "devices/1-2");
        fs::remove_file(t.0.join("net/eth2/mtu")).unwrap();
        assert_eq!(t.scan().len(), 1);
        fs::write(t.0.join("devices/1-2/idVendor"), "10000").unwrap();
        assert!(t.scan().is_empty());
    }
}
