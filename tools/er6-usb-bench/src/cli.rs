use crate::proto::MAX_PAYLOAD;
use std::net::{IpAddr, SocketAddr};

pub const HELP: &str = "er6-usb-bench
  --selftest [--base-port 0] [traffic options]
  --server [--bind IP:PORT | --base-port PORT]
  --client --target HOST [--base-port PORT] [traffic options]
  --help | --version
Default bind 127.0.0.1:4005. Four consecutive ports, base 1..65532.
Traffic options: --duration-ms 1..60000 (default 1000)
  --video-kbps 1..1000000 (default 8000) --video-bytes 1..1048576 (default 16384)
  --json (always enabled for selftest)";

#[derive(Debug, PartialEq)]
pub enum Mode {
    Help,
    Version,
    Selftest,
    Server(IpAddr),
    Client(String),
}
#[derive(Debug)]
pub struct Config {
    pub mode: Mode,
    pub base: u16,
    pub(crate) duration_ms: u64,
    pub(crate) video_kbps: u64,
    pub(crate) video_bytes: usize,
    pub json: bool,
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
    let mut mode = None;
    let mut bind = None;
    let mut target = None;
    let mut base = None;
    let mut duration = None;
    let mut rate = None;
    let mut size = None;
    let mut json = false;
    let mut seen = std::collections::HashSet::new();
    while let Some(key) = args.next() {
        if !seen.insert(key.clone()) {
            return Err(format!("duplicate {key}"));
        }
        let mut value = || {
            args.next()
                .filter(|v| !v.is_empty() && !v.starts_with('-'))
                .ok_or_else(|| format!("expected value for {key}"))
        };
        let mut number = |max: u64| {
            value()?
                .parse::<u64>()
                .ok()
                .filter(|n| *n <= max)
                .ok_or_else(|| format!("invalid {key}"))
        };
        match key.as_str() {
            "--selftest" | "--client" | "--server" | "--help" | "--version" => {
                if mode.replace(key.clone()).is_some() {
                    return Err("choose one mode".into());
                }
            }
            "--bind" => {
                bind = Some(
                    value()?
                        .parse::<SocketAddr>()
                        .map_err(|_| "invalid bind address")?,
                )
            }
            "--target" => target = Some(value()?),
            "--base-port" => base = Some(number(65532)? as u16),
            "--duration-ms" => duration = Some(number(60000)?),
            "--video-kbps" => rate = Some(number(1000000)?),
            "--video-bytes" => size = Some(number(MAX_PAYLOAD as u64)?),
            "--json" => json = true,
            _ => return Err(format!("unknown option {key}")),
        }
    }
    let traffic = duration.is_some() || rate.is_some() || size.is_some();
    if [duration, rate, size].contains(&Some(0)) {
        return Err("traffic options must be positive".into());
    }
    let mode = match mode.as_deref() {
        Some("--help") if seen.len() == 1 => Mode::Help,
        Some("--version") if seen.len() == 1 => Mode::Version,
        Some("--selftest") if target.is_none() && bind.is_none() && base.unwrap_or(0) == 0 => {
            base = Some(0);
            json = true;
            Mode::Selftest
        }
        Some("--server") if target.is_none() && !traffic => {
            let ip = if let Some(addr) = bind {
                if base.replace(addr.port()).is_some() {
                    return Err("bind already specifies port".into());
                }
                addr.ip()
            } else {
                IpAddr::from([127, 0, 0, 1])
            };
            Mode::Server(ip)
        }
        Some("--client") if bind.is_none() => {
            let host = target.ok_or("missing target")?;
            if host.chars().any(char::is_whitespace)
                || (host.contains(':') && host.parse::<IpAddr>().is_err())
            {
                return Err("expected host without port".into());
            }
            Mode::Client(host)
        }
        _ => return Err("missing mode or incompatible options".into()),
    };
    let base = base.unwrap_or(4005);
    if mode != Mode::Selftest && !(1..=65532).contains(&base) {
        return Err("invalid base port".into());
    }
    Ok(Config {
        mode,
        base,
        duration_ms: duration.unwrap_or(1000),
        video_kbps: rate.unwrap_or(8000),
        video_bytes: size.unwrap_or(16384) as usize,
        json,
    })
}
#[cfg(test)]
mod tests;
