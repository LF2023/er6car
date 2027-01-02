use crate::checks::*;
use crate::source::{Kind, Source};
use crate::{redact, run, sha256, Options, Report, Root, Status};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

pub(crate) const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
pub(crate) struct Memory(pub BTreeMap<String, String>);

impl Source for Memory {
    fn kind(&self, path: &str) -> io::Result<Kind> {
        if self.0.contains_key(path) { Ok(Kind::File) }
        else if self.0.keys().any(|k| k.starts_with(&format!("{path}/"))) { Ok(Kind::Directory) }
        else { Err(ErrorKind::NotFound.into()) }
    }
    fn read(&self, path: &str) -> io::Result<String> {
        self.0.get(path).cloned().ok_or(ErrorKind::NotFound.into())
    }
    fn hash(&self, path: &str) -> io::Result<String> {
        sha256::digest(self.read(path)?.as_bytes())
    }
    fn list(&self, path: &str) -> io::Result<Vec<String>> {
        let mut names: Vec<_> = self.0.keys().filter_map(|k|
            k.strip_prefix(&format!("{path}/"))?.split('/').next().map(String::from)
        ).collect();
        names.dedup();
        Ok(names)
    }
}

pub(crate) fn fixture() -> Memory {
    let mut m = BTreeMap::new();
    for (name, value) in [
        ("proc/mounts", "root / ext4 ro,noatime 0 0"),
        ("proc/er6-df", "Filesystem 1M-blocks Used Available Use% Mounted on\ndev 900 200 700 23% /data"),
        (UNIT, "[Service]\nExecStart=/bin/example"),
        (STATE, "ActiveState=active"),
        (AUDIO[1], "00-00: Asp Primary-RX"),
        ("proc/net/route", "eth0 00000000 00000000 0003 0 0 0 00000000 0 0 0"),
    ] { m.insert(name.into(), value.into()); }
    for iface in ["wwan0", "usb0"] {
        for (key, value) in [("operstate","down"), ("carrier","0"), ("mtu","1500")] {
            m.insert(format!("sys/class/net/{iface}/{key}"), value.into());
        }
    }
    m.insert(format!("{USB}/1/idVendor"), "05c6".into());
    m.insert(format!("{USB}/1/idProduct"), "902d".into());
    m.insert(format!("{BACKUP}/SHA256SUMS.txt"), format!("{ABC}  file"));
    m.insert(format!("{BACKUP}/file"), "abc".into());
    Memory(m)
}

// Never reuse or recursively remove an existing directory.
pub(crate) struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> io::Result<Self> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| ErrorKind::InvalidData)?.as_nanos();
        let path = std::env::current_dir()?.join(format!(".er6-test-{}-{now}", std::process::id()));
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir(&self.0); }
}

pub fn selftest() -> io::Result<Report> {
    let scratch = Scratch::new()?;
    // This probe belongs exclusively to selftest. No user root is accepted.
    let probe = scratch.0.join("probe");
    std::fs::OpenOptions::new().write(true).create_new(true).open(&probe)?;
    let digest = Root::new(&scratch.0).and_then(|r| r.hash("probe"));
    std::fs::remove_file(&probe)?;
    if digest? != sha256::digest(io::empty())? { return Err(ErrorKind::InvalidData.into()); }
    let empty = Root::new(&scratch.0)?;
    let opts = Options::default();
    let mut m = fixture();
    let report = run(&m, &opts)?;
    let sample = ["02","00","00","00","00","01"].join(":");
    if report.0.len() != 7 || report.overall() != Status::Pass
        || run(&empty, &opts)?.exit_code() != 1 || empty.read("../outside").is_ok()
        || redact(&sample) == sample {
        return Err(ErrorKind::InvalidData.into());
    }
    m.0.remove(STATE);
    if run(&m, &opts)?.overall() != Status::Warn { return Err(ErrorKind::InvalidData.into()); }
    m.0.insert(format!("{BACKUP}/file"), "changed".into());
    if run(&m, &opts)?.overall() != Status::Fail { return Err(ErrorKind::InvalidData.into()); }
    Ok(report)
}
