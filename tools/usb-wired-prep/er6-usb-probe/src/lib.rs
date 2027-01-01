use std::fs;
use std::path::{Path, PathBuf};

#[repr(C)]
pub struct UsbDevFsCtrlTransfer {
    pub b_request_type: u8,
    pub b_request: u8,
    pub w_value: u16,
    pub w_index: u16,
    pub w_length: u16,
    pub timeout: u32,
    pub data: *mut u8,
}

pub const USBDEVFS_CONTROL: usize = (3usize << 30)
    | (core::mem::size_of::<UsbDevFsCtrlTransfer>() << 16)
    | ((b'U' as usize) << 8);

#[derive(Debug, Default)]
pub struct UsbInterfaceInfo {
    pub number: u8,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    pub driver: Option<String>,
    pub networks: Vec<String>,
}

#[derive(Debug, Default)]
pub struct UsbDeviceInfo {
    pub busnum: u16,
    pub devnum: u16,
    pub vid: u16,
    pub pid: u16,
    pub speed: String,
    pub product: String,
    pub manufacturer: String,
    pub interfaces: Vec<UsbInterfaceInfo>,
}

pub fn is_huawei(vid: u16) -> bool {
    vid == 0x12d1
}

pub fn is_protected(vid: u16) -> bool {
    matches!(vid, 0x05c6 | 0x1d6b)
}

pub fn device_node_path(busnum: u16, devnum: u16) -> PathBuf {
    PathBuf::from(format!("/dev/bus/usb/{busnum:03}/{devnum:03}"))
}

fn attr(dir: &Path, key: &str) -> String {
    fs::read_to_string(dir.join(key)).unwrap_or_default().trim().to_owned()
}

// Discard labels containing conventional MAC spellings, including enx names.
fn label(value: String) -> String {
    let mut digits = 0;
    for c in value.chars() {
        if c.is_control() {
            return String::new();
        }
        if c.is_ascii_hexdigit() {
            digits += 1;
            if digits >= 12 {
                return String::new();
            }
        } else if !matches!(c, ':' | '-' | '.' | ' ') {
            digits = 0;
        }
    }
    value
}

fn interface(path: &Path) -> Option<UsbInterfaceInfo> {
    let byte = |key| u8::from_str_radix(&attr(path, key), 16).ok();
    let number = byte("bInterfaceNumber")?;
    let mut networks: Vec<_> = fs::read_dir(path.join("net"))
        .into_iter().flatten().flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .map(label)
        .filter(|name| !name.is_empty() && name != "usb0")
        .collect();
    networks.sort();
    Some(UsbInterfaceInfo {
        number,
        class: byte("bInterfaceClass")?,
        subclass: byte("bInterfaceSubClass")?,
        protocol: byte("bInterfaceProtocol")?,
        driver: fs::read_link(path.join("driver")).ok()
            .and_then(|link| Some(label(link.file_name()?.to_str()?.to_owned()))),
        networks,
    })
}

fn device(path: &Path) -> Option<UsbDeviceInfo> {
    let vid = u16::from_str_radix(&attr(path, "idVendor"), 16).ok()?;
    let mut info = UsbDeviceInfo {
        vid,
        pid: u16::from_str_radix(&attr(path, "idProduct"), 16).ok()?,
        busnum: attr(path, "busnum").parse().ok()?,
        devnum: attr(path, "devnum").parse().ok()?,
        ..Default::default()
    };
    if !is_protected(vid) {
        info.speed = label(attr(path, "speed"));
        info.product = label(attr(path, "product"));
        info.manufacturer = label(attr(path, "manufacturer"));
        info.interfaces = fs::read_dir(path).into_iter().flatten().flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(':'))
            .filter_map(|entry| interface(&entry.path()))
            .collect();
        info.interfaces.sort_by_key(|i| i.number);
    }
    Some(info)
}

fn scan(dir: &Path) -> std::io::Result<Vec<UsbDeviceInfo>> {
    let mut devices = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().contains(':') {
            if let Some(info) = device(&entry.path()) {
                devices.push(info);
            }
        }
    }
    devices.sort_by_key(|d| (d.busnum, d.devnum));
    Ok(devices)
}

pub fn scan_usb_devices(usb_dir: &Path) -> Vec<UsbDeviceInfo> {
    scan(usb_dir).unwrap_or_default()
}

pub fn system_devices() -> Result<Vec<UsbDeviceInfo>, String> {
    scan(Path::new("/sys/bus/usb/devices")).map_err(|e| format!("USB sysfs: {e}"))
}

pub fn validate_trigger_target(
    devices: &[UsbDeviceInfo],
    bus: Option<u16>,
    dev: Option<u16>,
) -> Result<&UsbDeviceInfo, String> {
    let mut matches = devices.iter().filter(|d| match (bus, dev) {
        (None, None) => is_huawei(d.vid),
        (Some(b), Some(n)) => (d.busnum, d.devnum) == (b, n),
        _ => false,
    });
    if bus.is_some() != dev.is_some() {
        return Err("supply --bus and --dev together".into());
    }
    let target = matches.next().ok_or("no matching Huawei target")?;
    if matches.next().is_some() {
        return Err("ambiguous target, specify unique --bus and --dev".into());
    }
    if is_protected(target.vid) || !is_huawei(target.vid) {
        return Err(format!("refusing VID {:04x}", target.vid));
    }
    if target.busnum == 0 || target.devnum == 0 {
        return Err("invalid USB address".into());
    }
    Ok(target)
}

fn hex_digits(input: &str) -> Result<&str, String> {
    let s = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")).unwrap_or(input);
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected hexadecimal digits".into());
    }
    Ok(s)
}

pub fn parse_hex(input: &str) -> Result<u16, String> {
    u16::from_str_radix(hex_digits(input)?, 16).map_err(|_| "hex value exceeds u16".into())
}

pub fn parse_payload(input: &str) -> Result<Vec<u8>, String> {
    let s = hex_digits(input)?;
    if s.len() % 2 != 0 || s.len() > 1024 {
        return Err("expected whole bytes, maximum 512 bytes".into());
    }
    (0..s.len()).step_by(2).map(|i| parse_hex(&s[i..i + 2]).map(|v| v as u8)).collect()
}

pub struct Control {
    pub request_type: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub timeout_ms: u32,
    pub payload: Vec<u8>,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            request_type: 0x40,
            request: 0x34,
            value: 0,
            index: 0,
            timeout_ms: 1500,
            payload: Vec::new(),
        }
    }
}

fn verify_descriptor(header: &[u8; 12], target: &UsbDeviceInfo) -> Result<(), String> {
    let vid = u16::from_le_bytes([header[8], header[9]]);
    let pid = u16::from_le_bytes([header[10], header[11]]);
    if header[..2] != [18, 1] || !is_huawei(vid) || (vid, pid) != (target.vid, target.pid) {
        return Err("usbfs device descriptor mismatch".into());
    }
    Ok(())
}

pub fn trigger(target: &UsbDeviceInfo, control: &mut Control) -> Result<usize, String> {
    use std::io::Read;

    if !cfg!(target_os = "linux") {
        return Err("trigger requires Linux usbfs".into());
    }
    if control.payload.len() > 512 || control.timeout_ms == 0 {
        return Err("invalid payload length or timeout".into());
    }
    let devices = system_devices()?;
    let live = validate_trigger_target(&devices, Some(target.busnum), Some(target.devnum))?;
    if (live.vid, live.pid) != (target.vid, target.pid) {
        return Err("sysfs target changed".into());
    }
    let path = device_node_path(live.busnum, live.devnum);
    let mut file = fs::OpenOptions::new().read(true).write(true).open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // Check the same open file before ioctl in case an address was reused.
    let mut header = [0; 12];
    file.read_exact(&mut header).map_err(|e| format!("USB descriptor: {e}"))?;
    verify_descriptor(&header, live)?;
    issue_control(&file, control)
}

#[cfg(unix)]
fn issue_control(file: &fs::File, control: &mut Control) -> Result<usize, String> {
    use std::os::unix::io::AsRawFd;
    extern "C" {
        fn ioctl(fd: i32, req: usize, ...) -> i32;
    }
    let mut transfer = UsbDevFsCtrlTransfer {
        b_request_type: control.request_type,
        b_request: control.request,
        w_value: control.value,
        w_index: control.index,
        w_length: control.payload.len() as u16,
        timeout: control.timeout_ms,
        data: if control.payload.is_empty() {
            std::ptr::null_mut()
        } else {
            control.payload.as_mut_ptr()
        },
    };
    // SAFETY: synchronous call, live fd, C layout, exclusive buffer of w_length bytes.
    let ptr: *mut UsbDevFsCtrlTransfer = &mut transfer;
    let rc = unsafe { ioctl(file.as_raw_fd(), USBDEVFS_CONTROL, ptr) };
    if rc < 0 {
        Err(format!("USBDEVFS_CONTROL: {}", std::io::Error::last_os_error()))
    } else {
        Ok(rc as usize)
    }
}

#[cfg(not(unix))]
fn issue_control(_: &fs::File, _: &mut Control) -> Result<usize, String> {
    Err("trigger requires Linux usbfs".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_abi() {
        let expected = match usize::BITS {
            32 => (16, 0xC010_5500usize),
            64 => (24, 0xC018_5500usize),
            _ => panic!("unsupported pointer width"),
        };
        assert_eq!((core::mem::size_of::<UsbDevFsCtrlTransfer>(), USBDEVFS_CONTROL), expected);
    }

    struct Fixture(PathBuf);

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn sysfs_inventory_and_privacy() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(".usb-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let fixture = Fixture(root);
        let dir = &fixture.0;
        for (name, bus, vid, pid) in [
            ("2-1", "2", "12d1", "107e"),
            ("5-1", "5", "05c6", "902d"),
            ("usb1", "1", "1d6b", "0002"),
        ] {
            let path = dir.join(name);
            fs::create_dir(&path).unwrap();
            for (key, value) in [
                ("busnum", bus), ("devnum", "3"), ("idVendor", vid), ("idProduct", pid),
                ("speed", "480"), ("manufacturer", "HUAWEI"), ("product", "LIO-AN00"),
                ("serial", "PRIVATE_MARKER"),
            ] {
                fs::write(path.join(key), format!("{value}\n")).unwrap();
            }
        }
        let path = dir.join("2-1/2-1:1.0");
        for name in ["usb0", "usb1", "enx112233445566"] {
            fs::create_dir_all(path.join("net").join(name)).unwrap();
        }
        fs::write(path.join("net/usb1/address"), "11:22:33:44:55:66").unwrap();
        for (key, value) in [
            ("bInterfaceNumber", "00"), ("bInterfaceClass", "02"),
            ("bInterfaceSubClass", "0d"), ("bInterfaceProtocol", "00"),
        ] {
            fs::write(path.join(key), value).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink("../../drivers/cdc_ncm", path.join("driver")).unwrap();
        let devices = scan_usb_devices(dir);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices.iter().filter(|d| is_protected(d.vid)).count(), 2);
        let d = validate_trigger_target(&devices, None, None).unwrap();
        assert_eq!((d.busnum, d.devnum, d.vid, d.pid), (2, 3, 0x12d1, 0x107e));
        assert_eq!((&*d.speed, &*d.manufacturer, &*d.product), ("480", "HUAWEI", "LIO-AN00"));
        assert_eq!(d.interfaces.len(), 1);
        let i = &d.interfaces[0];
        assert_eq!((i.number, i.class, i.subclass, i.protocol), (0, 2, 13, 0));
        #[cfg(unix)]
        assert_eq!(i.driver.as_deref(), Some("cdc_ncm"));
        assert_eq!(i.networks, ["usb1"]);
        let report = format!("{devices:?}");
        for secret in ["PRIVATE_MARKER", "11:22:33:44:55:66", "112233445566", "usb0"] {
            assert!(!report.contains(secret));
        }
    }

    fn phone(devnum: u16) -> UsbDeviceInfo {
        UsbDeviceInfo { busnum: 2, devnum, vid: 0x12d1, pid: 0x107e, ..Default::default() }
    }

    #[test]
    fn reject_other_vendors() {
        for (vid, pid) in [(0x05c6, 0x902d), (0x1d6b, 2), (0x1d6b, 3), (0xffff, 0x107e)] {
            let devices = [UsbDeviceInfo { vid, pid, ..phone(3) }];
            assert!(validate_trigger_target(&devices, Some(2), Some(3)).is_err());
            assert!(validate_trigger_target(&devices, None, None).is_err());
        }
    }

    #[test]
    fn require_unique_address() {
        let devices = [phone(3), phone(4)];
        assert!(validate_trigger_target(&devices, None, None).is_err());
        assert!(validate_trigger_target(&devices, Some(2), None).is_err());
        assert!(validate_trigger_target(&devices, None, Some(3)).is_err());
        assert!(validate_trigger_target(&devices, Some(2), Some(5)).is_err());
        assert_eq!(validate_trigger_target(&devices, Some(2), Some(4)).unwrap().devnum, 4);
        assert_eq!(validate_trigger_target(&devices[..1], None, None).unwrap().pid, 0x107e);
        assert_eq!(device_node_path(2, 3), PathBuf::from("/dev/bus/usb/002/003"));
    }

    #[test]
    fn detect_reused_address() {
        let mut h = [18, 1, 0, 2, 0, 0, 0, 64, 0xd1, 0x12, 0x7e, 0x10];
        assert!(verify_descriptor(&h, &phone(3)).is_ok());
        h[10] = 0x7f;
        assert!(verify_descriptor(&h, &phone(3)).is_err());
        h[8..12].copy_from_slice(&[0xc6, 0x05, 0x2d, 0x90]);
        assert!(verify_descriptor(&h, &phone(3)).is_err());
    }

    #[test]
    fn hex_and_payload_bounds() {
        assert_eq!(parse_hex("0XfFaB").unwrap(), 0xffab);
        assert!(parse_hex("10000").is_err());
        assert_eq!(parse_payload("0x00Ff").unwrap(), [0, 255]);
        for bad in ["", "0x", "abc", "gg", "+1", "é", "00 01"] {
            assert!(parse_payload(bad).is_err());
        }
        assert_eq!(parse_payload(&"ff".repeat(512)).unwrap().len(), 512);
        assert!(parse_payload(&"ff".repeat(513)).is_err());
    }

    #[test]
    fn redact_mac_labels() {
        for name in ["AA:bb:CC:dd:EE:ff", "00-11-22-33-44-55", "0011.2233.4455", "enx001122334455"] {
            assert!(label(name.into()).is_empty());
        }
    }
}
