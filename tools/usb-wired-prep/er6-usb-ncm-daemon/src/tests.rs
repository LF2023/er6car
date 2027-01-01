use crate::{Action::*, Event::*, State::*, *};

const PLUG: Event<'static> = Plug { vid: 0x12d1, port: "2-3" };
const REMOVE: Event<'static> = Unplug { port: "2-3" };

fn link() -> WiredNet {
    WiredNet {
        interface: "usb1".into(),
        driver: "cdc_ncm".into(),
        port: "2-3".into(),
        operstate: "up".into(),
        carrier: Some(true),
        mtu: 1500,
    }
}

#[test]
fn wired_lifecycle() {
    let mut a = TransportArbiter::default();
    assert_eq!(a.state(), Idle);
    assert!(a.handle(PLUG, 0).is_empty());
    assert_eq!(a.state(), WiredNegotiating);
    assert_eq!(a.handle(Link(&link()), 1), [PauseWirelessAdvertising, StartWired]);
    assert_eq!(a.state(), WiredActive);
    assert!(a.handle(WirelessRequested, 2).is_empty());
    assert!(a.handle(Link(&link()), 3).is_empty());
    assert_eq!(a.handle(REMOVE, 4), [StopWired, ResumeWirelessAdvertising]);
    assert_eq!(a.state(), Idle);
    assert_eq!(a.handle(WirelessRequested, 5), [StartWireless]);
}

#[test]
fn charging_only_until_disconnect() {
    let mut a = TransportArbiter::default();
    a.handle(WirelessRequested, 0);
    assert!(a.handle(PLUG, 1).is_empty());
    assert!(a.handle(Link(&link()), 2).is_empty());
    assert_eq!(a.state(), WirelessActive);
    a.handle(WirelessDisconnected, 3);
    assert_eq!(a.state(), WiredNegotiating);
}

#[test]
fn preempt_waits_for_ack() {
    let mut a = TransportArbiter::new(true);
    a.handle(WirelessRequested, 0);
    assert_eq!(a.handle(PLUG, 1), [StopWireless]);
    assert!(a.handle(PLUG, 2).is_empty());
    assert!(a.handle(Link(&link()), 3).is_empty());
    assert_eq!(a.state(), WirelessActive);
    a.handle(WirelessDisconnected, 4);
    a.handle(Link(&link()), 5);
    assert_eq!(a.state(), WiredActive);
}

#[test]
fn unplug_during_charging_cancels_pending_switch() {
    let mut a = TransportArbiter::default();
    a.handle(WirelessRequested, 0);
    a.handle(PLUG, 1);
    a.handle(REMOVE, 2);
    assert_eq!(a.state(), WirelessActive);
    a.handle(WirelessDisconnected, 3);
    assert_eq!(a.state(), Idle);
}

#[test]
fn rejects_other_devices_and_ports() {
    let mut a = TransportArbiter::default();
    a.handle(Plug { vid: 0x05c6, port: "2-3" }, 0);
    a.handle(Plug { vid: 0x12d1, port: "5-1" }, 1);
    assert_eq!(a.state(), Idle);
    a.handle(PLUG, 2);
    a.handle(Unplug { port: "5-1" }, 3);
    a.handle(Link(&WiredNet { port: "2-4".into(), ..link() }), 4);
    assert_eq!(a.state(), WiredNegotiating);
}

#[test]
fn requires_both_link_signals_and_ncm() {
    let mut a = TransportArbiter::default();
    a.handle(PLUG, 0);
    for net in [
        WiredNet { interface: "usb0".into(), ..link() },
        WiredNet { driver: "cdc_ether".into(), ..link() },
        WiredNet { carrier: None, ..link() },
        WiredNet { carrier: Some(false), ..link() },
        WiredNet { operstate: "down".into(), ..link() },
    ] {
        assert!(a.handle(Link(&net), 1).is_empty());
        assert_eq!(a.state(), WiredNegotiating);
    }
}

#[test]
fn link_loss_restores_advertising() {
    let mut a = TransportArbiter::default();
    a.handle(PLUG, 0);
    a.handle(Link(&link()), 1);
    let down = WiredNet { carrier: None, ..link() };
    assert_eq!(a.handle(Link(&down), 2), [StopWired, ResumeWirelessAdvertising]);
    assert_eq!(a.state(), WiredNegotiating);
}

#[test]
fn backoff_is_bounded_and_ignores_early_events() {
    let mut a = TransportArbiter::default();
    a.handle(PLUG, 0);
    a.handle(SetupFailed, 1);
    assert_eq!(a.state(), WiredNegotiating);
    let mut now = 2;
    for delay in [1000, 2000, 4000, 8000, 16000, 30000, 30000] {
        a.handle(SetupFailed, now);
        assert_eq!(a.retry_at_ms(), Some(now + delay));
        now += delay;
        a.handle(Tick, now - 1);
        a.handle(Link(&link()), now - 1);
        assert_eq!(a.state(), FaultCooldown);
        a.handle(Tick, now);
        assert_eq!(a.state(), WiredNegotiating);
    }
}

#[test]
fn wireless_can_start_during_cooldown() {
    let mut a = TransportArbiter::default();
    a.handle(PLUG, 0);
    a.handle(SetupFailed, 1);
    a.handle(SetupFailed, 2);
    assert_eq!(a.handle(WirelessRequested, 3), [StartWireless]);
    a.handle(WirelessDisconnected, 4);
    assert_eq!(a.state(), FaultCooldown);
    a.handle(WirelessRequested, 5);
    a.handle(Tick, 2000);
    assert_eq!(a.state(), WirelessActive);
    a.handle(WirelessDisconnected, 2001);
    assert_eq!(a.state(), WiredNegotiating);
}

fn plan(strings: &[&str]) -> Result<UsbSwitchSequence, PlanError> {
    UsbSwitchSequence::new(0x12d1, "2-3", Some("usb1"), strings)
}

#[test]
fn minimal_sequence_has_exact_setup_packets() {
    let seq = plan(&[]).unwrap();
    assert_eq!(seq.preview().len(), 2);
    assert_eq!(seq.get_protocol(), &ControlTransfer {
        request_type: 0xc0, request: 0x33, value: 0, index: 0, length: 2, payload: vec![],
    });
    assert_eq!(seq.after_protocol(&[1, 0]).unwrap(), &[ControlTransfer {
        request_type: 0x40, request: 0x35, value: 0, index: 0, length: 0, payload: vec![],
    }]);
}

#[test]
fn rejects_invalid_protocol_replies() {
    let seq = plan(&[]).unwrap();
    for reply in [&[][..], &[1], &[0, 0], &[1, 0, 0]] {
        assert_eq!(seq.after_protocol(reply), Err(PlanError::InvalidProtocol));
    }
    assert!(seq.after_protocol(&[0, 1]).is_ok());
}

#[test]
fn strings_use_byte_lengths_and_indices() {
    let seq = plan(&["华", "b", "c", "d", "e", &"x".repeat(63)]).unwrap();
    let rest = seq.after_protocol(&[2, 0]).unwrap();
    assert_eq!(rest.len(), 7);
    for (i, step) in rest[..6].iter().enumerate() {
        assert_eq!((step.request_type, step.request, step.index), (0x40, 0x34, i as u16));
        assert_eq!(step.payload.last(), Some(&0));
        assert_eq!(step.length as usize, step.payload.len());
    }
    assert_eq!(rest[0].payload.as_slice(), "华\0".as_bytes());
    assert_eq!(rest[5].length, 64);
    assert_eq!(rest[6].request, 0x35);
}

#[test]
fn rejects_bad_strings() {
    for s in ["", "a\0b", &"x".repeat(64), &"华".repeat(22)] {
        assert_eq!(plan(&[s]).unwrap_err(), PlanError::InvalidString(0));
    }
    assert_eq!(plan(&["x"; 7]).unwrap_err(), PlanError::TooManyStrings);
}

#[test]
fn rejects_protected_targets() {
    for vid in [0x05c6, 0x1d6b, 0x1234] {
        assert_eq!(UsbSwitchSequence::new(vid, "2-3", None, &[]).unwrap_err(),
                   PlanError::ForbiddenTarget);
    }
    assert!(UsbSwitchSequence::new(0x12d1, "2-3", Some("usb0"), &[]).is_err());
    assert!(UsbSwitchSequence::new(0x12d1, "5-1", None, &[]).is_err());
}

#[test]
fn status_escapes_json_and_omits_port() {
    let net = WiredNet { interface: "a\"\n\\".into(), carrier: None, ..link() };
    assert_eq!(net.status_json(),
        r#"{"interface":"a\"\u000a\\","driver":"cdc_ncm","operstate":"up","carrier":null,"mtu":1500,"ready":false}"#);
}

#[cfg(unix)]
mod sysfs {
    use super::*;
    use std::{fs, os::unix::fs::symlink, path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::current_dir().unwrap().join(format!(
                ".sysfs-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }

        fn add(&self, name: &str, port: &str, vendor: &str, driver: &str) {
            let bus = self.0.join("bus/usb/devices");
            let parent = bus.join(port);
            let device = bus.join(format!("{port}:1.0"));
            let net = self.0.join("class/net").join(name);
            for dir in [&parent, &device, &net] {
                fs::create_dir_all(dir).unwrap();
            }
            fs::write(parent.join("idVendor"), vendor).unwrap();
            fs::write(parent.join("serial"), "PRIVATE-SERIAL").unwrap();
            symlink(&device, net.join("device")).unwrap();
            symlink(format!("../../drivers/{driver}"), device.join("driver")).unwrap();
            for (attr, value) in [
                ("carrier", "1\n"), ("operstate", "up\n"), ("mtu", "1500\n"),
                ("address", "de:ad:be:ef:00:01"),
            ] {
                fs::write(net.join(attr), value).unwrap();
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn discovers_only_huawei_and_cleans_up() {
        let f = Fixture::new();
        f.add("usb0", "5-1", "05c6", "rndis_host");
        f.add("usb1", "2-3", "12D1\n", "cdc_ncm");
        f.add("usb2", "2-4", "05c6", "cdc_ncm");
        f.add("usb3", "2-5", "12d1", "unknown");
        let nets = poll_wired_net(&f.0).unwrap();
        assert_eq!(nets, [link()]);
        let json = nets[0].status_json();
        for private in ["PRIVATE-SERIAL", "de:ad:be:ef:00:01", "address", "serial"] {
            assert!(!json.contains(private));
        }
        let dir = f.0.clone();
        drop(f);
        assert!(!dir.exists());
    }

    #[test]
    fn independent_port_and_name_exclusions() {
        let f = Fixture::new();
        f.add("renamed", "5-1", "12d1", "cdc_ncm");
        f.add("usb0", "2-3", "12d1", "cdc_ncm");
        assert!(poll_wired_net(&f.0).unwrap().is_empty());
    }

    #[test]
    fn reports_other_drivers_without_activating_projection() {
        let f = Fixture::new();
        f.add("eth2", "1-2.3", "12d1", "rndis_host");
        f.add("eth1", "1-2.4", "12d1", "cdc_ether");
        fs::remove_file(f.0.join("class/net/eth1/carrier")).unwrap();
        let nets = poll_wired_net(&f.0).unwrap();
        assert_eq!(nets.len(), 2);
        assert_eq!(nets[0].driver, "cdc_ether");
        assert_eq!(nets[0].carrier, None);
        assert_eq!(nets[1].driver, "rndis_host");
        assert!(nets.iter().all(|n| !n.ready()));
    }
}
