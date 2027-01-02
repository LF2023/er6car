#![forbid(unsafe_code)]

use er6_cockpit_hud::{collector, http};
use std::{env, net::TcpListener, path::PathBuf, process::ExitCode};

fn run() -> Result<(), &'static str> {
    let mut args = env::args_os().skip(1);
    let mut root = PathBuf::from("/");
    let mut listen = "127.0.0.1:8787".parse::<std::net::SocketAddr>().unwrap();
    let mut snapshot = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("er6-cockpit-hud [--listen 127.0.0.1:8787] [--root DIR] [--snapshot] [--help] [--version]");
                return Ok(());
            }
            Some("--version" | "-V") => {
                println!("er6-cockpit-hud {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            Some("--root") => root = args.next().ok_or("missing root")?.into(),
            Some("--listen") => {
                listen = args.next().and_then(|v| v.to_str()?.parse().ok()).ok_or("invalid address")?;
            }
            Some("--snapshot") => snapshot = true,
            _ => return Err("invalid option, see --help"),
        }
    }
    if snapshot {
        println!("{}", collector::collect(&root).json());
        return Ok(());
    }
    let listener = TcpListener::bind(listen).map_err(|_| "bind failed")?;
    eprintln!("Listening on {}", listener.local_addr().map_err(|_| "address unavailable")?);
    http::serve(listener, &root).map_err(|_| "listener failed")
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
