use crate::{
    cli::Config,
    proto,
    stats::{Report, Samples},
};
use std::{
    io,
    net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs},
    sync::{Barrier, OnceLock},
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(3);

fn configure(stream: TcpStream) -> io::Result<TcpStream> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    Ok(stream)
}
fn echo(stream: TcpStream) -> io::Result<()> {
    let mut socket = configure(stream)?;
    // A paced video stream can be idle for the entire run.
    socket.set_read_timeout(Some(Duration::from_secs(65)))?;
    let mut body = Vec::new();
    while let Some((seq, time)) = proto::receive(&mut socket, &mut body)? {
        proto::send(&mut socket, seq, time, &body)?;
    }
    Ok(())
}
fn listeners(ip: IpAddr, base: u16) -> io::Result<Vec<TcpListener>> {
    (0..4)
        .map(|i| TcpListener::bind((ip, if base == 0 { 0 } else { base + i })))
        .collect()
}
pub fn server(ip: IpAddr, base: u16) -> io::Result<()> {
    if !(1..=65532).contains(&base) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let sockets = listeners(ip, base)?;
    eprintln!("Listening on {ip} ports {base}..{}", base + 3);
    thread::scope(|scope| {
        for socket in sockets {
            scope.spawn(move || {
                for connection in socket.incoming() {
                    match connection {
                        Ok(stream) => {
                            if let Err(e) = echo(stream) {
                                eprintln!("echo: {e}")
                            }
                        }
                        Err(e) => {
                            eprintln!("accept: {e}");
                            thread::sleep(Duration::from_millis(100));
                        }
                    }
                }
            });
        }
    });
    Ok(())
}

fn exchange(
    socket: &mut TcpStream,
    body: &[u8],
    reply: &mut Vec<u8>,
    start: Instant,
    samples: &mut Samples,
) -> io::Result<()> {
    let seq = samples.stats.packets_sent as u32;
    let sent = start.elapsed().as_micros() as u64;
    proto::send(socket, seq, sent, body)?;
    samples.stats.packets_sent += 1;
    let header = proto::receive(socket, reply)?;
    let arrived = start.elapsed().as_micros() as u64;
    if header != Some((seq, sent)) || reply != body {
        return Err(io::ErrorKind::InvalidData.into());
    }
    samples.record(body.len(), arrived - sent);
    Ok(())
}

fn measure(streams: Vec<TcpStream>, cfg: &Config) -> Report {
    let gate = Barrier::new(4);
    let epoch = OnceLock::new();
    let duration = Duration::from_millis(cfg.duration_ms);
    // Limit sample storage to 1000 video frames/s even for tiny payloads.
    let video_us = (cfg.video_bytes as u64 * 8000)
        .div_ceil(cfg.video_kbps)
        .max(1000);
    let profiles = [
        (32, 100_000),
        (cfg.video_bytes, video_us),
        (3840, 20_000),
        (64, 50_000),
    ];
    let runs = thread::scope(|scope| {
        let mut jobs = Vec::new();
        for (mut socket, (size, interval)) in streams.into_iter().zip(profiles) {
            let (gate, epoch) = (&gate, &epoch);
            jobs.push(scope.spawn(move || {
                let body = vec![0x5a; size];
                let mut reply = Vec::with_capacity(size);
                let mut samples = Samples::default();
                gate.wait();
                let start = *epoch.get_or_init(Instant::now);
                let end = start + duration;
                let mut next = start;
                loop {
                    if let Err(e) = exchange(&mut socket, &body, &mut reply, start, &mut samples) {
                        eprintln!("exchange: {e}");
                        samples.stats.errors += 1;
                        break;
                    }
                    next += Duration::from_micros(interval);
                    thread::sleep(next.min(end).saturating_duration_since(Instant::now()));
                    if Instant::now() >= end {
                        break;
                    }
                }
                samples
            }));
        }
        jobs.into_iter().map(|job| job.join().unwrap()).collect()
    });
    Report::new(runs, epoch.get().unwrap().elapsed())
}

fn connect(addr: SocketAddr) -> io::Result<TcpStream> {
    configure(TcpStream::connect_timeout(&addr, TIMEOUT)?)
}
pub fn client(host: &str, cfg: &Config) -> io::Result<Report> {
    if !(1..=65532).contains(&cfg.base) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut error = io::ErrorKind::AddrNotAvailable.into();
    for mut addr in (host, cfg.base).to_socket_addrs()? {
        let streams = (0..4)
            .map(|i| {
                addr.set_port(cfg.base + i);
                connect(addr)
            })
            .collect::<io::Result<Vec<_>>>();
        match streams {
            Ok(s) => return Ok(measure(s, cfg)),
            Err(e) => error = e,
        }
    }
    Err(error)
}

pub fn selftest(cfg: &Config) -> io::Result<Report> {
    let sockets = listeners(IpAddr::from([127, 0, 0, 1]), 0)?;
    thread::scope(|scope| {
        let mut streams = Vec::new();
        let mut jobs = Vec::new();
        for listener in sockets {
            streams.push(connect(listener.local_addr()?)?);
            let (peer, _) = listener.accept()?;
            jobs.push(scope.spawn(move || echo(peer)));
        }
        let report = measure(streams, cfg);
        for job in jobs {
            job.join().unwrap()?;
        }
        Ok(report)
    })
}
#[cfg(test)]
mod tests;
