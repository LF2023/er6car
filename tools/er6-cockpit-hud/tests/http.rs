#![forbid(unsafe_code)]
mod common;

use common::Fixture;
use er6_cockpit_hud::http;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn exchange(request: &str) -> (String, String) {
    let fixture = Fixture::new();
    fixture.write("tmp/hellocar.log", "transport_selected wifi\nmedia_live\nopaque");
    fixture.write("trusted_peers", "anonymous\n");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        http::handle(stream, &fixture.0).unwrap();
    });
    let mut client = TcpStream::connect(addr).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    client.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    // A peer rejecting an oversized header may close with unread bytes.
    let mut data = Vec::new();
    if let Err(err) = client.read_to_end(&mut data) {
        assert_eq!(err.kind(), std::io::ErrorKind::ConnectionReset);
        assert!(request.len() > 4096);
    }
    response.push_str(std::str::from_utf8(&data).unwrap());
    server.join().unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(head.lines().any(|line| line == format!("Content-Length: {}", body.len())));
    assert!(head.contains("Connection: close"));
    assert!(!response.contains("anonymous"));
    assert!(!response.contains("opaque"));
    (head.to_owned(), body.to_owned())
}

fn get(path: &str) -> String {
    let (head, body) = exchange(&format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n"));
    assert!(head.starts_with("HTTP/1.1 200 OK"));
    assert!(head.contains(if path == "/" { "text/html" } else { "application/json" }));
    body
}

#[test]
fn dashboard() {
    let page = get("/");
    assert!(page.contains("/api/status") && page.contains("setInterval(refresh,2000)"));
}

#[test]
fn no_external_links() {
    let page = get("/").to_ascii_lowercase();
    assert!(!page.contains("http://") && !page.contains("https://"));
}

#[test]
fn status() {
    let body = get("/api/status");
    assert!(body.contains("\"transport_selected\":\"wifi\""));
    assert!(body.contains("\"trusted_peers\":1"));
}

#[test]
fn events() {
    assert_eq!(get("/api/events"), r#"["transport_selected=wifi","media_live=true","[redacted]"]"#);
}

#[test]
fn health() {
    assert_eq!(get("/api/health"), r#"{"ok":true,"version":"0.1.0"}"#);
}

#[test]
fn post() {
    let (head, body) = exchange("POST /api/status HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 405") && head.contains("Allow: GET"));
    assert_eq!(body, r#"{"error":"405 Method Not Allowed"}"#);
}

#[test]
fn unknown() {
    let (head, body) = exchange("GET /nope HTTP/1.1\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 404"));
    assert_eq!(body, r#"{"error":"404 Not Found"}"#);
}

#[test]
fn oversized() {
    let request = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(4096));
    let (head, _) = exchange(&request);
    assert!(head.starts_with("HTTP/1.1 431"));
}

#[test]
fn exact_limit() {
    let prefix = "GET /api/health HTTP/1.1\r\nX: ";
    let request = format!("{prefix}{}\r\n\r\n", "a".repeat(4096 - prefix.len() - 4));
    assert!(exchange(&request).0.starts_with("HTTP/1.1 200"));
}

#[test]
fn get_body_rejected() {
    assert!(exchange("GET / HTTP/1.1\r\nContent-Length: 4\r\n\r\n").0.starts_with("HTTP/1.1 413"));
}

#[test]
fn incomplete_timeout() {
    assert!(exchange("GET / HTTP/1.1\r\n").0.starts_with("HTTP/1.1 408"));
}
