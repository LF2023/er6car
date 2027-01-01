#![forbid(unsafe_code)]

use er6_hud_viewer::serve_connection;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::thread;
use std::time::Duration;

fn exchange(request: &str, status: &str) -> (String, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let mut client = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).unwrap();
    let (server, _) = listener.accept().unwrap();
    let worker = thread::spawn(move || {
        serve_connection(server, Path::new(".absent-hud-test/metadata.json")).unwrap();
    });
    let timeout = Some(Duration::from_secs(4));
    client.set_read_timeout(timeout).unwrap();
    client.set_write_timeout(timeout).unwrap();
    client.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    client.read_to_string(&mut response).unwrap();
    worker.join().unwrap();
    let (header, body) = response.split_once("\r\n\r\n").unwrap();
    assert_eq!(header.lines().next().unwrap(), format!("HTTP/1.1 {status}"));
    assert!(header.contains("X-Content-Type-Options: nosniff"));
    assert!(header.contains("Cache-Control: no-store"));
    assert!(header.contains(&format!("Content-Length: {}\r\n", body.len())));
    (header.into(), body.into())
}

#[test]
fn health() {
    let (header, body) = exchange("GET /healthz HTTP/1.1\r\nHost: localhost\r\n\r\n", "200 OK");
    assert!(header.contains("Content-Type: application/json"));
    assert_eq!(body, r#"{"ok":true}"#);
}

#[test]
fn metadata_when_idle() {
    let (_, body) = exchange("GET /api/metadata HTTP/1.1\r\nHost: localhost\r\n\r\n", "200 OK");
    assert_eq!(body, r#"{"active":false,"stale":true,"reason":"missing"}"#);
}

#[test]
fn offline_page() {
    let (header, body) = exchange("GET / HTTP/1.1\r\nHost: localhost\r\n\r\n", "200 OK");
    assert!(header.contains("Content-Type: text/html; charset=utf-8"));
    assert!(header.contains("Content-Security-Policy: default-src 'none'"));
    for expected in ["<!doctype html>", "下一路段", "<progress", "/api/metadata",
                     "setInterval(poll, 1000)", "textContent"] {
        assert!(body.contains(expected));
    }
    for forbidden in ["innerHTML", "https://", "http://"] {
        assert!(!body.contains(forbidden));
    }
}

#[test]
fn rejects_post() {
    let (header, _) = exchange(
        "POST /api/metadata HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n",
        "405 Method Not Allowed",
    );
    assert!(header.contains("Allow: GET"));
}

#[test]
fn unknown_route() {
    exchange("GET /nope HTTP/1.1\r\nHost: localhost\r\n\r\n", "404 Not Found");
}

#[test]
fn bounded_header() {
    let prefix = "GET /healthz HTTP/1.1\r\nHost: localhost\r\nX-Test: ";
    let full = format!("{}{}", prefix, "a".repeat(4096 - prefix.len()));
    exchange(&format!("{}\r\n\r\n", &full[..4092]), "200 OK");
    exchange(&full, "431 Request Header Fields Too Large");
}
