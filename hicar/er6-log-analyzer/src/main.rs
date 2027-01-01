#![forbid(unsafe_code)]

use std::{env, path::PathBuf, process::ExitCode};

const HELP: &str = "用法: er6-log-analyzer <LOG_DIR> [--json] [--help] [--version]
离线检查 consumer.log、hellocar.log 和 audio.log，缺失文件跳过。
退出码 0 表示报告已生成，2 表示参数或读取错误。";

fn run() -> Result<(), &'static str> {
    let mut dir = None;
    let mut json = false;
    for arg in env::args_os().skip(1) {
        if arg == "--help" || arg == "-h" {
            println!("{HELP}");
            return Ok(());
        } else if arg == "--version" || arg == "-V" {
            println!("er6-log-analyzer {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        } else if arg == "--json" {
            json = true;
        } else if arg.to_string_lossy().starts_with('-') || dir.is_some() {
            return Err(HELP);
        } else {
            dir = Some(PathBuf::from(arg));
        }
    }
    let report = er6_log_analyzer::analyze_dir(dir.ok_or(HELP)?)
        .map_err(|_| "无法读取日志目录或文件，请检查路径和权限。")?;
    println!("{}", if json { report.to_json() } else { report.to_text() });
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
