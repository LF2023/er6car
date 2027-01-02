use super::*;
use crate::cli::parse;
#[test]
fn bad_ack() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut socket = connect(listener.local_addr().unwrap()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    let job = thread::spawn(move || {
        let mut buf = vec![];
        let (seq, time) = proto::receive(&mut peer, &mut buf).unwrap().unwrap();
        proto::send(&mut peer, seq + 1, time, &buf).unwrap();
    });
    let mut samples = Samples::default();
    assert!(exchange(&mut socket, b"x", &mut vec![], Instant::now(), &mut samples).is_err());
    assert_eq!(samples.stats.loss(), 1);
    assert_eq!(samples.stats.bytes, 0);
    job.join().unwrap();
}
#[test]
fn four_distinct_ports() {
    let sockets = listeners([127, 0, 0, 1].into(), 0).unwrap();
    let ports: std::collections::HashSet<_> = sockets
        .iter()
        .map(|s| s.local_addr().unwrap().port())
        .collect();
    assert_eq!(ports.len(), 4);
    assert!(!ports.contains(&0));
}
#[test]
fn parallel_runs() {
    thread::scope(|scope| {
        for size in [512, 32768] {
            scope.spawn(move || {
                let cfg = parse(
                    format!("--selftest --duration-ms 80 --video-bytes {size}")
                        .split_whitespace()
                        .map(String::from),
                )
                .unwrap();
                let r = selftest(&cfg).unwrap();
                assert!(r.ok());
                for (s, n) in r.channels.iter().zip([32, size, 3840, 64]) {
                    assert_eq!(s.bytes, n * s.packets_received);
                    assert!(s.p50_us <= s.p95_us && s.p95_us <= s.p99_us);
                }
                assert_eq!(
                    r.aggregate.bytes,
                    r.channels.iter().map(|s| s.bytes).sum::<u64>()
                );
                assert!(r.aggregate.throughput_mbps > 0.);
            });
        }
    });
}
