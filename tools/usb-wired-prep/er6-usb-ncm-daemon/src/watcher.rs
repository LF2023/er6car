use crate::protected_port;
use std::{fs, io, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WiredNet {
    pub interface: String,
    pub port: String,
    pub driver: String,
    pub operstate: String,
    pub carrier: Option<bool>,
    pub mtu: u32,
}

impl WiredNet {
    pub(crate) fn is_ncm(&self) -> bool {
        self.driver == "cdc_ncm" && self.interface != "usb0" && !self.interface.is_empty()
            && !protected_port(&self.port)
    }

    pub fn ready(&self) -> bool {
        self.is_ncm() && self.carrier == Some(true) && self.operstate == "up"
    }

    pub fn status_json(&self) -> String {
        let carrier = match self.carrier {
            Some(true) => "1",
            Some(false) => "0",
            None => "null",
        };
        format!(
            r#"{{"interface":{},"driver":{},"operstate":{},"carrier":{},"mtu":{},"ready":{}}}"#,
            quoted(&self.interface), quoted(&self.driver), quoted(&self.operstate),
            carrier, self.mtu, self.ready()
        )
    }
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '\x00'..='\x1f' => out.push_str(&format!("\\u{:04x}", ch as u32)),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Root is /sys or a fixture mirroring the Linux class and bus symlinks.
pub fn poll_wired_net(root: &Path) -> io::Result<Vec<WiredNet>> {
    let bus = root.join("bus/usb/devices");
    let _bus_entries = fs::read_dir(&bus)?;
    let mut found = Vec::new();
    for entry in fs::read_dir(root.join("class/net"))? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name == "usb0" {
            continue;
        }
        // Inspect link text before following even a renamed T-Box interface.
        let path = entry.path();
        if let Ok(link) = fs::read_link(&path) {
            if blocked(&link) {
                continue;
            }
        }
        if let Some(net) = inspect(&path, name, &bus) {
            found.push(net);
        }
    }
    found.sort_by(|a, b| a.interface.cmp(&b.interface));
    Ok(found)
}

fn blocked(path: &Path) -> bool {
    path.iter().any(|part| {
        let s = part.to_string_lossy();
        s == "usb0" || protected_port(&s)
    })
}

fn inspect(path: &Path, name: &str, bus: &Path) -> Option<WiredNet> {
    let device = fs::read_link(path.join("device")).ok()?;
    if blocked(&device) {
        return None;
    }
    let id = device.file_name()?.to_str()?;
    let (port, config) = id.split_once(':')?;
    let (bus_no, ports) = port.split_once('-')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(bus_no) || !ports.split('.').all(digits) || !config.split('.').all(digits) {
        return None;
    }
    let vendor = fs::read_to_string(bus.join(port).join("idVendor")).ok()?;
    if !vendor.trim().eq_ignore_ascii_case("12d1") {
        return None;
    }
    let driver_link = fs::read_link(bus.join(id).join("driver")).ok()?;
    let driver = driver_link.file_name()?.to_str()?;
    if !matches!(driver, "cdc_ncm" | "cdc_ether" | "rndis_host") {
        return None;
    }
    let read = |attr: &str| fs::read_to_string(path.join(attr)).ok().map(|s| s.trim().to_owned());
    Some(WiredNet {
        interface: name.to_owned(),
        port: port.to_owned(),
        driver: driver.to_owned(),
        operstate: read("operstate")?,
        // Linux may return EINVAL for carrier while the interface is down.
        carrier: match read("carrier").as_deref() {
            Some("1") => Some(true),
            Some("0") => Some(false),
            _ => None,
        },
        mtu: read("mtu")?.parse().ok()?,
    })
}
