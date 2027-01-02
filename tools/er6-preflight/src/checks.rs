use super::{check, Check, Options, Source, Status::*};
use crate::source::{relative, Kind};
use std::io::ErrorKind::NotFound;

pub(crate) const BACKUP: &str = "data/hellocar/backups/v26-before-p1";
pub(crate) const LOCKS: [&str; 3] = [
    "data/hellocar/.ops-lock", "data/carplay/.ops-lock", "tmp/er6-projection.lock",
];
pub(crate) const UNIT: &str = "etc/systemd/system/hellocar-daily.service";
pub(crate) const STATE: &str = "run/systemd/er6-hellocar-state";
pub(crate) const USB: &str = "sys/bus/usb/devices";
pub(crate) const AUDIO: [&str; 3] = ["proc/asound/cards", "proc/asound/pcm", "etc/asound.state"];

pub(crate) fn mount(root: &dyn Source) -> Check {
    let mut flags = None;
    if let Ok(text) = root.read("proc/mounts") {
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            if fields.nth(1) == Some("/") {
                flags = fields.nth(1).map(|opts| {
                    let has = |s| opts.split(',').any(|v| v == s);
                    (has("ro"), has("rw"))
                });
            }
        }
    }
    let (status, msg) = match flags {
        Some((true, false)) => (Pass, "根挂载只读 ro"),
        Some((_, true)) => (Warn, "根挂载可写 rw"),
        _ => (Warn, "无法确认根挂载只读，检查 mounts 或符号链接"),
    };
    check("root_ro", status, msg, vec![])
}

pub(crate) fn backup(root: &dyn Source) -> Check {
    let fail = |msg| check("v26_backup", Fail, msg, vec![]);
    let manifest = match root.read(&format!("{BACKUP}/SHA256SUMS.txt")) {
        Err(e) if e.kind() == NotFound => root.read(&format!("{BACKUP}/sha256sums.txt")),
        other => other,
    };
    let Ok(text) = manifest else { return fail("备份清单缺失或不可读"); };
    let mut count = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let Some((hash, tail)) = line.split_once(char::is_whitespace) else {
            return fail("清单格式错误");
        };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return fail("摘要格式错误");
        }
        // sha256sum uses a space or '*' as its mode marker. Remaining
        // whitespace is part of the filename, not a separator.
        let path = tail.strip_prefix([' ', '*']).unwrap_or(tail);
        if !relative(path) { return fail("拒绝不安全的备份路径"); }
        match root.hash(&format!("{BACKUP}/{path}")) {
            Ok(actual) if actual.eq_ignore_ascii_case(hash) => count += 1,
            Ok(_) => return fail("备份摘要不匹配"),
            Err(_) => return fail("备份文件缺失、链接或不可读"),
        }
    }
    if count == 0 { return fail("空清单"); }
    check("v26_backup", Pass, "备份摘要全部匹配", vec![format!("files={count}")])
}

pub(crate) fn available(text: &str) -> Option<u64> {
    let mut unit = None;
    for line in text.lines() {
        let f: Vec<_> = line.split_whitespace().collect();
        if f.last() == Some(&"/data") && f.len() >= 5 {
            let n = f.len();
            let free = f[n-3].parse::<u64>().ok()?;
            f[n-2].strip_suffix('%')?.parse::<u64>().ok()?;
            return Some(free / unit?);
        }
        for field in f {
            match field.to_ascii_lowercase().as_str() {
                "1024-blocks" | "1k-blocks" | "kbytes" => unit = Some(1024),
                "1m-blocks" | "1048576-blocks" | "mbytes" | "1m" => unit = Some(1),
                _ => (),
            }
        }
    }
    None
}

pub(crate) fn space(root: &dyn Source, o: &Options, supplied: Option<String>) -> Check {
    let text = supplied.or_else(|| match root.read("proc/er6-df") {
        Err(e) if e.kind() == NotFound => root.read("var/lib/er6-preflight/df.txt").ok(),
        other => other.ok(),
    });
    let Some(free) = text.as_deref().and_then(available) else {
        return check("data_space", Warn, "需外层只读采集含单位与 /data 的 df 快照", vec![]);
    };
    let status = if free < o.min { Fail } else if free < o.warn { Warn } else { Pass };
    check("data_space", status, "/data 剩余空间",
        vec![format!("available={free} MiB min={} warn={}", o.min, o.warn)])
}

pub(crate) fn locks(root: &dyn Source) -> Check {
    let mut details = Vec::new();
    let mut status = Pass;
    for path in LOCKS {
        let label = match root.kind(path) {
            Err(e) if e.kind() == NotFound => "absent".into(),
            Err(_) => "inaccessible or linked parent".into(),
            Ok(Kind::Link) => "symlink".into(),
            Ok(Kind::Other) => "special".into(),
            Ok(Kind::Directory) => match root.list(path) {
                Ok(entries) => format!("directory entries={}", entries.len()),
                Err(_) => "directory unreadable".into(),
            },
            Ok(Kind::File) => match root.read(path) {
                Ok(text) => format!("file lines={}", text.lines().count()),
                Err(_) => "file unreadable".into(),
            },
        };
        if label != "absent" { status = Warn; }
        details.push(format!("/{path} {label}"));
    }
    check("locks", status, if status == Pass { "无残留锁" } else { "存在锁或无法排除占用" }, details)
}

pub(crate) fn network(root: &dyn Source) -> Check {
    let mut status = Pass;
    let mut details = Vec::new();
    for iface in ["wwan0", "usb0"] {
        let attr = |key| root.read(&format!("sys/class/net/{iface}/{key}")).ok()
            .map(|s| s.trim().to_owned());
        let state = match attr("operstate").as_deref() {
            Some("up") => "up",
            Some("down") => "down",
            _ => "unknown",
        };
        let carrier = attr("carrier").and_then(|s| s.parse::<u8>().ok()).filter(|n| *n <= 1);
        let mtu = attr("mtu").and_then(|s| s.parse::<u32>().ok()).filter(|n| (68..=65535).contains(n));
        if !matches!((state, carrier), ("down", Some(0)) | ("up", Some(1))) || mtu.is_none()
            || (iface == "usb0" && state == "up") {
            status = Warn;
        }
        details.push(format!("{iface} {state} carrier={} mtu={}",
            carrier.map_or("?".into(), |n| n.to_string()), mtu.map_or("?".into(), |n| n.to_string())));
    }
    let mut known = false;
    let mut bad = false;
    if let Ok(routes) = root.read("proc/net/route") {
        for row in routes.lines().filter(|s| !s.trim().is_empty()) {
            let f: Vec<_> = row.split_whitespace().collect();
            if f[0] == "Iface" { continue; }
            if f.len() < 8 || f[1].len() != 8 || f[7].len() != 8 || u32::from_str_radix(f[1], 16).is_err()
                || u32::from_str_radix(f[7], 16).is_err() {
                status = Warn;
                continue;
            }
            known = true;
            if f[1] == "00000000" && f[7] == "00000000" && matches!(f[0], "wwan0" | "usb0") {
                details.push(format!("default via {}", f[0]));
                bad = true;
            }
        }
    }
    if !known { status = Warn; details.push("route unknown".into()); }
    else if !bad { details.push("no default via wwan0/usb0".into()); }
    let mut found = false;
    if let Ok(names) = root.list(USB) {
        for name in names {
            if !relative(&name) { status = Warn; continue; }
            let read = |k| root.read(&format!("{USB}/{name}/{k}"));
            match (read("idVendor"), read("idProduct")) {
                (Ok(v), Ok(p)) => found |= v.trim().eq_ignore_ascii_case("05c6") && p.trim() == "902d",
                _ => status = Warn,
            }
        }
    }
    if !found { status = Warn; }
    details.push(if found { "T-Box present" } else { "T-Box unconfirmed" }.into());
    check("net_isolation", if bad { Fail } else { status }, "接口与默认路由只读检查", details)
}

pub(crate) fn daily(root: &dyn Source, supplied: Option<String>) -> Check {
    let mut service = false;
    let mut valid = false;
    if let Ok(unit) = root.read(UNIT) {
        for line in unit.lines().map(str::trim) {
            if line.starts_with('[') { service = line == "[Service]"; }
            if service {
                if let Some((key, value)) = line.split_once('=') {
                    if key.trim() == "ExecStart" { valid = !value.trim().is_empty(); }
                }
            }
        }
    }
    if !valid { return check("hellocar_daily", Fail, "服务缺失或 Service/ExecStart 无效", vec![]); }
    let text = supplied.or_else(|| root.read(STATE).ok()).unwrap_or_default();
    let state = text.lines().find_map(|l| l.trim().strip_prefix("ActiveState=")).unwrap_or(text.trim());
    let (status, msg) = match state {
        "active" => (Pass, "服务结构正常，状态 active"),
        "failed" => (Fail, "服务状态 failed"),
        _ => (Warn, "服务结构正常，缺少状态或未确认 active"),
    };
    check("hellocar_daily", status, msg, vec![])
}

pub(crate) fn audio(root: &dyn Source, supplied: Option<String>) -> Check {
    let (texts, expected) = match supplied {
        Some(s) => (vec![s], 1),
        None => (AUDIO.iter().filter_map(|p| root.read(p).ok()).collect(), AUDIO.len()),
    };
    let count = texts.iter().flat_map(|s| s.lines()).filter(|l|
        l.split_once("Asp Primary-").is_some_and(|(_, suffix)| suffix.starts_with(char::is_alphanumeric))
    ).count();
    let complete = texts.len() == expected && texts.iter().all(|s| !s.trim().is_empty());
    let status = if count > 0 { Pass } else if complete { Fail } else { Warn };
    check("alsa_asp", status, "Asp Primary 通道检查",
        vec![format!("sources={}/{expected} matching_lines={count}", texts.len())])
}
