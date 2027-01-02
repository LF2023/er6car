use crate::{hwnearby::Packet, sysfs::Phone};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    BeforeTransfer,
    TransferAttempted,
}

#[cfg(any(target_os = "linux", test))]
mod abi {
    use super::Phone;
    use crate::sysfs::allowed;
    use std::os::raw::{c_ulong, c_void};

    #[repr(C)]
    pub(super) struct UsbDevFsCtrlTransfer {
        pub request_type: u8,
        pub request: u8,
        pub value: u16,
        pub index: u16,
        pub length: u16,
        pub timeout_ms: u32,
        pub data: *mut c_void,
    }

    pub(super) const USBDEVFS_CONTROL: c_ulong =
        0xc000_5500 | ((std::mem::size_of::<UsbDevFsCtrlTransfer>() as c_ulong) << 16);

    pub(super) fn matches_descriptor(d: &[u8; 12], p: &Phone) -> bool {
        let vid = u16::from_le_bytes([d[8], d[9]]);
        let pid = u16::from_le_bytes([d[10], d[11]]);
        d[..2] == [18, 1] && p.eligible() && allowed(vid) && vid == p.vid && pid == p.pid
    }
}

#[cfg(target_os = "linux")]
pub fn send(p: &Phone, packet: &Packet) -> Result<(), Failure> {
    use self::abi::{matches_descriptor, UsbDevFsCtrlTransfer, USBDEVFS_CONTROL};
    use std::fs::OpenOptions;
    use std::io::Read;
    use std::os::raw::{c_int, c_ulong};
    use std::os::unix::io::AsRawFd;

    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    if !p.eligible() || p.ncm || p.iface.is_some() {
        return Err(Failure::BeforeTransfer);
    }
    let path = format!("/dev/bus/usb/{:03}/{:03}", p.bus, p.dev);
    let mut fd = OpenOptions::new().read(true).write(true).open(path)
        .map_err(|_| Failure::BeforeTransfer)?;
    let mut descriptor = [0; 12];
    fd.read_exact(&mut descriptor).map_err(|_| Failure::BeforeTransfer)?;
    if !matches_descriptor(&descriptor, p) {
        return Err(Failure::BeforeTransfer);
    }
    let data = packet.bytes();
    let mut ctrl = UsbDevFsCtrlTransfer {
        request_type: 0x40,
        request: 0x34,
        value: 0,
        index: 0x00a0,
        length: data.len() as u16,
        timeout_ms: 3000,
        data: data.as_ptr() as *mut _,
    };
    // SAFETY: the same owned fd stays open, ctrl has the Linux C layout,
    // and this synchronous OUT request only reads the live packet buffer.
    let rc = unsafe {
        ioctl(fd.as_raw_fd(), USBDEVFS_CONTROL, &mut ctrl as *mut UsbDevFsCtrlTransfer)
    };
    if rc == data.len() as c_int {
        Ok(())
    } else {
        // Even EINTR or a short write can mean the phone received the request.
        Err(Failure::TransferAttempted)
    }
}

#[cfg(not(target_os = "linux"))]
pub fn send(_: &Phone, _: &Packet) -> Result<(), Failure> {
    Err(Failure::BeforeTransfer)
}

#[cfg(test)]
mod tests {
    use super::abi::*;
    use super::Phone;

    #[test]
    fn native_abi() {
        let size = std::mem::size_of::<UsbDevFsCtrlTransfer>();
        match usize::BITS {
            32 => assert_eq!((size, USBDEVFS_CONTROL), (16, 0xc010_5500)),
            64 => assert_eq!((size, USBDEVFS_CONTROL), (24, 0xc018_5500)),
            _ => panic!("unsupported ABI"),
        }
    }

    fn phone() -> Phone {
        Phone { path: "1-2".into(), vid: 0x12d1, pid: 0x1234, bus: 1, dev: 2,
                ncm: false, iface: None }
    }

    #[test]
    fn descriptor_identity() {
        let mut d = [18, 1, 0, 2, 0, 0, 0, 64, 0xd1, 0x12, 0x34, 0x12];
        assert!(matches_descriptor(&d, &phone()));
        d[11] = 0;
        assert!(!matches_descriptor(&d, &phone()));
        d[11] = 0x12;
        d[1] = 2;
        assert!(!matches_descriptor(&d, &phone()));
    }

    #[test]
    fn deny_even_matching_forbidden_vid() {
        for vid in [0x05c6u16, 0x1d6b, 0x1234] {
            let mut p = phone();
            p.vid = vid;
            let mut d = [18, 1, 0, 2, 0, 0, 0, 64, 0, 0, 0x34, 0x12];
            d[8..10].copy_from_slice(&vid.to_le_bytes());
            assert!(!matches_descriptor(&d, &p));
        }
    }
}
