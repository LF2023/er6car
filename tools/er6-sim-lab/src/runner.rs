use crate::ccmp::Packet;
use crate::hichain::{self, Peer, Radio, SCRIPT};
use crate::rtsp_fuzz::{self as rtsp, CONTROL, SILENCE_MS};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

pub const ROUNDS: usize = 32;

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "unexpected simulator record")
}

fn check(ok: bool) -> io::Result<()> {
    if ok { Ok(()) } else { Err(invalid()) }
}

fn configure(stream: &TcpStream) -> io::Result<()> {
    let timeout = Some(Duration::from_secs(5));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    stream.set_nodelay(true)
}

// Local record layer, separate from the CCMP fixture header.
fn send(out: &mut impl Write, data: &[u8]) -> io::Result<()> {
    check((1..=4096).contains(&data.len()))?;
    out.write_all(&(data.len() as u16).to_be_bytes())?;
    out.write_all(data)
}

fn receive(input: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut size = [0; 2];
    input.read_exact(&mut size)?;
    let len = u16::from_be_bytes(size) as usize;
    check((1..=4096).contains(&len))?;
    let mut buf = vec![0; len];
    input.read_exact(&mut buf)?;
    Ok(buf)
}

fn exchange(s: &mut TcpStream, data: &[u8]) -> io::Result<Vec<u8>> {
    send(s, data)?;
    receive(s)
}

fn record_text(s: &mut TcpStream) -> io::Result<String> {
    String::from_utf8(receive(s)?).map_err(|_| invalid())
}

fn server_packet(s: &mut TcpStream, expected: Packet, reply: Packet) -> io::Result<()> {
    check(Packet::decode(&receive(s)?) == Some(expected))?;
    send(s, &reply.encode().ok_or_else(invalid)?)
}

// Virtual milliseconds since the final control message. Media renews liveness
// without changing the control timestamp.
fn active_at(now: u32, last_media: Option<u32>) -> bool {
    now <= 8000 || matches!(last_media, Some(t) if t <= now && now - t <= 1000)
}

fn server_session(s: &mut TcpStream, next: bool) -> io::Result<()> {
    server_packet(s, Packet::Link, Packet::Link)?;
    server_packet(s, Packet::Request(19), Packet::Reply(19))?;
    check(hichain::valid_usb(&record_text(s)?))?;
    send(s, hichain::RESPONSE.as_bytes())?;
    server_packet(s, Packet::Request(20), Packet::Reply(20))?;
    check(record_text(s)? == CONTROL)?;
    send(s, rtsp::response(next, 2).as_bytes())?;
    for (i, expected) in rtsp::mic(next).iter().enumerate() {
        let raw = record_text(s)?;
        check(&raw == expected && rtsp::sequence(&raw) == Some(14 + i as u8))?;
        let ready = if next { i == 2 } else { i == 3 };
        send(s, if ready { b"ready" } else { b"pending" })?;
    }
    if next {
        // Only media ticks arrive while the virtual control clock is idle.
        let mut last_media = 0;
        while last_media < SILENCE_MS {
            let tick = record_text(s)?;
            let now = tick.strip_prefix("media ").ok_or_else(invalid)?
                .parse::<u32>().map_err(|_| invalid())?;
            check(now == last_media + 1000 && active_at(now, Some(last_media)))?;
            last_media = now;
        }
        check(last_media > 8000)?;
        send(s, b"active")?;
    }
    Ok(())
}

fn mock(mut s: TcpStream, rounds: usize) -> io::Result<()> {
    for _ in 0..rounds {
        let mut radio = Radio::default();
        for _ in SCRIPT {
            let request = record_text(&mut s)?;
            let (action, mac) = request.split_once(' ').ok_or_else(invalid)?;
            check(matches!(action, "select" | "probe"))?;
            let select = action == "select";
            let allowed = radio.visit(mac, select);
            let active = radio.active.map(Peer::mac).unwrap_or("-");
            send(&mut s, format!("{allowed} {active}").as_bytes())?;
            if allowed && select {
                server_session(&mut s, radio.active == Some(Peer::Mate80Sim))?;
            }
        }
    }
    Ok(())
}

fn client_packet(s: &mut TcpStream, request: Packet, expected: Packet) -> io::Result<()> {
    let reply = exchange(s, &request.encode().ok_or_else(invalid)?)?;
    check(Packet::decode(&reply) == Some(expected))
}

fn client_session(s: &mut TcpStream, next: bool) -> io::Result<()> {
    client_packet(s, Packet::Link, Packet::Link)?;
    client_packet(s, Packet::Request(19), Packet::Reply(19))?;
    let reply = exchange(s, hichain::wired_payload().as_bytes())?;
    check(hichain::valid_response(std::str::from_utf8(&reply).map_err(|_| invalid())?))?;
    client_packet(s, Packet::Request(20), Packet::Reply(20))?;
    let response = exchange(s, CONTROL.as_bytes())?;
    let raw = std::str::from_utf8(&response).map_err(|_| invalid())?;
    check(rtsp::sequence(raw) == Some(2) && raw.matches("RTSP/1.0").count() == 1 + next as usize)?;
    let steps = rtsp::mic(next);
    for (i, step) in steps.iter().enumerate() {
        let state = exchange(s, step.as_bytes())?;
        check(if i + 1 == steps.len() { state == b"ready" } else { state == b"pending" })?;
    }
    if next {
        for ms in (1000..=SILENCE_MS).step_by(1000) {
            send(s, format!("media {ms}").as_bytes())?;
        }
        check(receive(s)? == b"active")?;
    }
    Ok(())
}

fn client(mut s: TcpStream, rounds: usize) -> io::Result<()> {
    for _ in 0..rounds {
        for (peer, select, expected) in SCRIPT {
            let action = if select { "select" } else { "probe" };
            let request = format!("{action} {}", peer.mac());
            let reply = exchange(&mut s, request.as_bytes())?;
            let allowed = peer != Peer::Phone3Sim;
            let active = expected.map(Peer::mac).unwrap_or("-");
            check(reply == format!("{allowed} {active}").as_bytes())?;
            if select && allowed {
                client_session(&mut s, peer == Peer::Mate80Sim)?;
            }
        }
    }
    Ok(())
}

pub fn run(rounds: usize) -> io::Result<()> {
    check(rounds > 0)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let local = TcpStream::connect_timeout(&listener.local_addr()?, Duration::from_secs(5))?;
    let (remote, addr) = listener.accept()?;
    drop(listener);
    check(addr == local.local_addr()?)?;
    configure(&local)?;
    configure(&remote)?;
    let handle = thread::Builder::new().spawn(move || mock(remote, rounds))?;
    let result = client(local, rounds);
    let server = handle.join().map_err(|_| invalid())?;
    result.and(server)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_with_media() {
        assert!(active_at(SILENCE_MS, Some(8000)));
        assert!(active_at(8000, None));
    }

    #[test]
    fn silence_without_media() {
        assert!(!active_at(8001, None));
        assert!(!active_at(SILENCE_MS, Some(7000)));
    }

    #[test]
    fn loopback_e2e() { run(1).unwrap(); }

    #[test]
    fn repeated_switches() { run(8).unwrap(); }

    #[test]
    fn empty_stress_rejected() { assert!(run(0).is_err()); }

    #[test]
    fn record_boundaries() {
        let mut buf = Vec::new();
        send(&mut buf, &[1; 4096]).unwrap();
        send(&mut buf, b"x").unwrap();
        let mut input = buf.as_slice();
        assert_eq!(receive(&mut input).unwrap(), vec![1; 4096]);
        assert_eq!(receive(&mut input).unwrap(), b"x");
    }

    #[test]
    fn invalid_record_sizes() {
        for size in [0, 4097, 65535] {
            assert!(send(&mut Vec::new(), &vec![0; size]).is_err());
            assert_eq!(receive(&mut &(size as u16).to_be_bytes()[..]).unwrap_err().kind(),
                ErrorKind::InvalidData);
        }
    }

    #[test]
    fn short_record() {
        assert_eq!(receive(&mut &[0, 2, 1][..]).unwrap_err().kind(), ErrorKind::UnexpectedEof);
    }
}
