use super::*;
use checks::*;
use selftest::{fixture, Scratch, ABC};
use source::{relative, Kind};

#[test]
fn sha_empty() {
    assert_eq!(sha256::digest(&b""[..]).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}
#[test]
fn sha_abc() { assert_eq!(sha256::digest(&b"abc"[..]).unwrap(), ABC); }
#[test]
fn sha_two_blocks() {
    let s = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    assert_eq!(sha256::digest(s.as_bytes()).unwrap(),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
}
#[test]
fn sha_million() {
    use std::io::Read;
    assert_eq!(sha256::digest(io::repeat(b'a').take(1_000_000)).unwrap(),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

fn secret(s: String) {
    assert_eq!(redact(&s), "[REDACTED]");
    assert!(!quote(&s).contains(&s));
}
fn mac(sep: &str) -> String { ["02","0a","0B","00","01","FE"].join(sep) }
#[test]
fn redact_mac() { secret(mac(":")); secret(mac("-")); }
#[test]
fn redact_other_mac_formats() { secret(mac("")); secret(["020a","0B00","01FE"].join(".")); }
#[test]
fn redact_dev() { secret(["dev", &mac("_")].join("_")); }
#[test]
fn redact_vin() { secret(["LAA","12345","6789","ABCDE"].concat()); }
#[test]
fn redact_serial() { secret(["serial", "_number", "=", "example"].concat()); }
#[test]
fn redact_passwords() {
    for key in ["password","PSK","Passwd","pwd","密码"] {
        secret([key, " : ", "example"].concat());
    }
}
#[test]
fn redact_private() { secret(["-----","BEGIN ","RSA ","PRIVATE ", "KEY","-----"].concat()); }
#[test]
fn json_escape() { assert_eq!(quote("中\"\\\n\t\r\0"), r#""中\"\\\n\t\r\u0000""#); }
#[test]
fn traversal() {
    for bad in ["../abc", "a/../b", "/etc", ".","", r"C:\a", r"..\a"] {
        assert!(!relative(bad));
    }
    assert!(relative("./folder/file"));
}

#[cfg(unix)]
#[test]
fn real_links() {
    use std::os::unix::fs::symlink;
    let temp = Scratch::new().unwrap();
    let link = temp.0.join("link");
    symlink(".", &link).unwrap();
    let root = Root::new(&temp.0).unwrap();
    assert_eq!(root.kind("link").unwrap(), Kind::Link);
    assert!(root.read("link").is_err());
    assert!(root.kind("link/link").is_err());
    assert!(Root::new(&link).is_err());
    std::fs::remove_file(link).unwrap();
}

#[test]
fn mount_ro() { assert_eq!(mount(&fixture()).status, Pass); }
#[test]
fn mount_rw() {
    let mut m = fixture();
    m.0.insert("proc/mounts".into(), "x / ext4 rw,errors=remount-ro".into());
    assert_eq!(mount(&m).status, Warn);
}
#[test]
fn mount_missing() {
    let mut m = fixture();
    m.0.remove("proc/mounts");
    assert_eq!(mount(&m).status, Warn);
}
#[test]
fn backup_matches() { assert_eq!(backup(&fixture()).status, Pass); }
#[test]
fn backup_lowercase_binary() {
    let mut m = fixture();
    m.0.remove(&format!("{BACKUP}/SHA256SUMS.txt"));
    m.0.insert(format!("{BACKUP}/sha256sums.txt"), format!("{ABC} *file\r\n"));
    assert_eq!(backup(&m).status, Pass);
}
#[test]
fn backup_changed() {
    let mut m = fixture();
    m.0.insert(format!("{BACKUP}/file"), "ab".into());
    assert_eq!(backup(&m).status, Fail);
}
#[test]
fn backup_missing() {
    let mut m = fixture();
    m.0.remove(&format!("{BACKUP}/file"));
    assert_eq!(backup(&m).status, Fail);
    m.0.clear();
    assert_eq!(backup(&m).status, Fail);
}
#[test]
fn backup_invalid() {
    let mut m = fixture();
    for row in ["", "  ", "xxx file", &format!("{ABC} ../file"), &format!("{ABC} /file")] {
        m.0.insert(format!("{BACKUP}/SHA256SUMS.txt"), row.into());
        m.0.insert(format!("{BACKUP}/../file"), "abc".into());
        assert_eq!(backup(&m).status, Fail);
    }
}
#[test]
fn df_k() {
    for unit in ["1024-blocks", "1K-blocks"] {
        assert_eq!(available(&format!("Filesystem {unit} Used Available Capacity Mounted on\nx 999999 1 524287 1% /data")), Some(511));
    }
}
#[test]
fn df_m_thresholds() {
    for (free, expected) in [(255,Fail),(256,Warn),(511,Warn),(512,Pass)] {
        let s = format!("Filesystem 1M-blocks Used Available Use% Mounted on\nx 900 0 {free} 1% /data");
        assert_eq!(space(&fixture(), &Options::default(), Some(s)).status, expected);
    }
}
#[test]
fn df_missing() {
    let mut m = fixture();
    m.0.remove("proc/er6-df");
    assert_eq!(space(&m, &Options::default(), None).status, Warn);
    assert_eq!(available("Filesystem 1M-blocks\nx 10 1 9 10% /data2"), None);
}
#[test]
fn df_fallback() {
    let mut m = fixture();
    let text = m.0.remove("proc/er6-df").unwrap();
    m.0.insert("var/lib/er6-preflight/df.txt".into(), text);
    assert_eq!(space(&m, &Options { min: 701, warn: 702, ..Options::default() }, None).status, Fail);
}
#[test]
fn locks_clear() { assert_eq!(locks(&fixture()).status, Pass); }
#[test]
fn lock_files() {
    for path in LOCKS {
        let mut m = fixture();
        m.0.insert(path.into(), mac(":"));
        let c = locks(&m);
        assert_eq!(c.status, Warn);
        assert!(!c.details.join("").contains(&mac(":")));
    }
}
#[test]
fn lock_directory() {
    let mut m = fixture();
    m.0.insert(format!("{}/owner", LOCKS[0]), "1".into());
    assert!(locks(&m).details[0].contains("directory entries=1"));
}
#[cfg(unix)]
#[test]
fn real_lock_and_backup_links() {
    use std::fs;
    use std::os::unix::fs::symlink;
    let temp = Scratch::new().unwrap();
    let p = &temp.0;
    let root = Root::new(p).unwrap();
    fs::create_dir_all(p.join(BACKUP)).unwrap();
    symlink(".", p.join(LOCKS[0])).unwrap();
    assert!(locks(&root).details[0].contains("symlink"));
    assert_eq!(locks(&root).status, Warn);
    fs::remove_file(p.join(LOCKS[0])).unwrap();
    fs::write(p.join(LOCKS[0]), [255]).unwrap();
    assert!(locks(&root).details[0].contains("unreadable"));
    fs::remove_file(p.join(LOCKS[0])).unwrap();
    let dir = p.join(BACKUP);
    fs::write(dir.join("SHA256SUMS.txt"), format!("{ABC}  file")).unwrap();
    fs::write(dir.join("original"), "abc").unwrap();
    symlink("original", dir.join("file")).unwrap();
    assert_eq!(backup(&root).status, Fail);
    fs::remove_file(dir.join("file")).unwrap();
    fs::rename(dir.join("original"), dir.join("file")).unwrap();
    assert_eq!(backup(&root).status, Pass);
    for file in ["file", "SHA256SUMS.txt"] { fs::remove_file(dir.join(file)).unwrap(); }
    for d in [BACKUP, "data/hellocar/backups", "data/hellocar", "data"] {
        fs::remove_dir(p.join(d)).unwrap();
    }
}
#[test]
fn network_good() {
    let c = network(&fixture());
    assert_eq!(c.status, Pass);
    assert!(c.details.join("").contains("T-Box present"));
}
#[test]
fn network_default() {
    for dev in ["wwan0","usb0"] {
        let mut m = fixture();
        m.0.insert("proc/net/route".into(), format!("{dev} 00000000 00000000 0001 0 0 0 00000000"));
        assert_eq!(network(&m).status, Fail);
    }
}
#[test]
fn network_no_leaks() {
    let mut m = fixture();
    for key in ["address","operstate","mtu"] {
        m.0.insert(format!("sys/class/net/usb0/{key}"), mac(":"));
    }
    let r = run(&m, &Options::default()).unwrap();
    assert_eq!(r.overall(), Warn);
    assert!(!r.json().contains(&mac(":")));
}
#[test]
fn network_missing() {
    for key in [format!("{USB}/1/idProduct"),"sys/class/net/wwan0/carrier".into(),"proc/net/route".into()] {
        let mut m = fixture();
        m.0.remove(&key);
        assert_eq!(network(&m).status, Warn);
    }
}
#[test]
fn daily_state() {
    let mut m = fixture();
    assert_eq!(daily(&m, None).status, Pass);
    m.0.remove(STATE);
    assert_eq!(daily(&m, None).status, Warn);
    assert_eq!(daily(&m, Some("failed".into())).status, Fail);
}
#[test]
fn daily_invalid() {
    let mut m = fixture();
    m.0.remove(UNIT);
    assert_eq!(daily(&m, None).status, Fail);
    for s in ["[Unit]\nExecStart=x", "[Service]\n#ExecStart=x", "[Service]\nExecStart="] {
        m.0.insert(UNIT.into(), s.into());
        assert_eq!(daily(&m, None).status, Fail);
    }
}
#[test]
fn audio_present() { assert_eq!(audio(&fixture(), None).status, Pass); }
#[test]
fn audio_absent() {
    let mut m = fixture();
    m.0.clear();
    assert_eq!(audio(&m, None).status, Warn);
    for path in AUDIO { m.0.insert(path.into(), "other".into()); }
    assert_eq!(audio(&m, None).status, Fail);
}
#[test]
fn snapshot_override() {
    let mut m = fixture();
    m.0.insert("sound".into(), "other".into());
    let o = Options { alsa: Some("sound".into()), ..Options::default() };
    assert_eq!(run(&m, &o).unwrap().exit_code(), 1);
}
#[test]
fn overall_counts() {
    let mut m = fixture();
    let opts = Options::default();
    assert_eq!(run(&m, &opts).unwrap().exit_code(), 0);
    m.0.remove(STATE);
    let r = run(&m, &opts).unwrap();
    assert_eq!(r.exit_code(), 0);
    assert!(r.json().contains(r#""PASS":6,"WARN":1,"FAIL":0"#));
    m.0.remove(UNIT);
    assert_eq!(run(&m, &opts).unwrap().exit_code(), 1);
}
