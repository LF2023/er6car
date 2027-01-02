use crate::collector::collect;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

const DASH: &str = include_str!("hud.html");
const JSON: &str = "application/json; charset=utf-8";
const LIMIT: usize = 4096;

fn respond(socket: &mut TcpStream, status: &str, mime: &str, body: &str) -> io::Result<()> {
    let allow = if status.starts_with("405") { "Allow: GET\r\n" } else { "" };
    write!(socket, "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\
        Cache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\
        Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'\r\n\
        {allow}\r\n{body}", body.len())
}

fn error(socket: &mut TcpStream, status: &str) -> io::Result<()> {
    respond(socket, status, JSON, &format!("{{\"error\":\"{status}\"}}"))
}

fn dispatch(socket: &mut TcpStream, root: &Path, request: &str, extra: bool) -> io::Result<()> {
    let mut lines = request.split("\r\n");
    let mut words = lines.next().unwrap_or_default().split(' ');
    let (method, path, version) = (words.next(), words.next(), words.next());
    if words.next().is_some() || !matches!(version, Some("HTTP/1.1" | "HTTP/1.0")) {
        return error(socket, "400 Bad Request");
    }
    if method != Some("GET") {
        return error(socket, "405 Method Not Allowed");
    }
    if extra { return error(socket, "413 Payload Too Large"); }
    for line in lines.take_while(|line| !line.is_empty()) {
        let Some((name, value)) = line.split_once(':') else {
            return error(socket, "400 Bad Request");
        };
        if name.trim().eq_ignore_ascii_case("transfer-encoding")
            || (name.trim().eq_ignore_ascii_case("content-length") && value.trim() != "0")
        {
            return error(socket, "413 Payload Too Large");
        }
    }
    match path {
        Some("/") => respond(socket, "200 OK", "text/html; charset=utf-8", DASH),
        Some("/api/status") => respond(socket, "200 OK", JSON, &collect(root).json()),
        Some("/api/events") => respond(socket, "200 OK", JSON, &collect(root).events_json()),
        Some("/api/health") => respond(socket, "200 OK", JSON, "{\"ok\":true,\"version\":\"0.1.0\"}"),
        _ => error(socket, "404 Not Found"),
    }
}

pub fn handle(mut socket: TcpStream, root: &Path) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(2);
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut buf = [0; LIMIT];
    let mut used: usize = 0;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return error(&mut socket, "408 Request Timeout"); }
        socket.set_read_timeout(Some(remaining))?;
        let count = match socket.read(&mut buf[used..]) {
            Ok(0) => return error(&mut socket, "400 Bad Request"),
            Ok(n) => n,
            Err(e) if matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => {
                return error(&mut socket, "408 Request Timeout");
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let start = used.saturating_sub(3);
        used += count;
        if let Some(offset) = buf[start..used].windows(4).position(|w| w == b"\r\n\r\n") {
            let end = start + offset + 4;
            return match std::str::from_utf8(&buf[..end]) {
                Ok(request) => dispatch(&mut socket, root, request, end != used),
                Err(_) => error(&mut socket, "400 Bad Request"),
            };
        }
        if used == LIMIT { return error(&mut socket, "431 Request Header Fields Too Large"); }
    }
}

pub fn serve(listener: TcpListener, root: &Path) -> io::Result<()> {
    for incoming in listener.incoming() {
        let socket = incoming?;
        // One connection at a time bounds memory on the head unit.
        let _ = handle(socket, root);
    }
    Ok(())
}
