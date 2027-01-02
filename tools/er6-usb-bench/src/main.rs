#![forbid(unsafe_code)]
use er6_usb_bench::{
    cli::{parse, Mode, HELP},
    client, selftest, server, Stats,
};
use std::process::ExitCode;

fn row(name: &str, s: &Stats) {
    println!("{name}  {} bytes  {:.3} Mbps  sent {} received {} loss {} errors {}  jitter {:.2} us  P50/P95/P99 {}/{}/{} us",s.bytes,s.throughput_mbps,s.packets_sent,s.packets_received,s.loss(),s.errors,s.jitter_us,s.p50_us,s.p95_us,s.p99_us);
}
fn main() -> ExitCode {
    let cfg = match parse(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}\n{HELP}");
            return ExitCode::from(2);
        }
    };
    let result = match &cfg.mode {
        Mode::Help => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Mode::Version => {
            println!("er6-usb-bench {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Mode::Server(ip) => server(*ip, cfg.base).map(|_| None),
        Mode::Client(host) => client(host, &cfg).map(Some),
        Mode::Selftest => selftest(&cfg).map(Some),
    };
    match result {
        Ok(Some(report)) => {
            if cfg.json {
                println!("{}", report.json())
            } else {
                for (i, s) in report.channels.iter().enumerate() {
                    row(&(4005 + i).to_string(), s)
                }
                row("aggregate", &report.aggregate);
            }
            if !report.ok() {
                return ExitCode::FAILURE;
            }
        }
        Ok(None) => (),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
