#![forbid(unsafe_code)]

use er6_hud_viewer::{load, serve_connection};
use std::env;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "er6-hud-viewer [--metadata-path PATH] [--bind ADDR] [--once]
  --metadata-path PATH  元数据文件（默认 /run/hellocar/metadata.json）
  --bind ADDR           监听地址（默认 127.0.0.1:18080）
  --once                打印一次摘要后退出
  --help                显示帮助
  --version             显示版本";

fn run() -> Result<(), String> {
    let mut path = PathBuf::from("/run/hellocar/metadata.json");
    let mut bind = String::from("127.0.0.1:18080");
    let mut once = false;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--metadata-path") => {
                path = args.next().filter(|v| !v.is_empty()).ok_or("缺少 PATH")?.into();
            }
            Some("--bind") => {
                bind = args.next().and_then(|v| v.into_string().ok()).ok_or("缺少有效 ADDR")?;
            }
            Some("--once") => once = true,
            Some("--help") => {
                println!("{HELP}");
                return Ok(());
            }
            Some("--version") => {
                println!("er6-hud-viewer {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            _ => return Err(HELP.into()),
        }
    }
    if once {
        println!("{}", load(&path).summary());
        return Ok(());
    }
    let listener = TcpListener::bind(bind).map_err(|e| e.to_string())?;
    eprintln!("HUD http://{}/", listener.local_addr().map_err(|e| e.to_string())?);
    for incoming in listener.incoming() {
        let stream = incoming.map_err(|e| e.to_string())?;
        // A disconnected or timed-out client must not stop the listener.
        let _ = serve_connection(stream, &path);
    }
    Ok(())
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
