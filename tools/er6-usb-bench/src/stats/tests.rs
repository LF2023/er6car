use super::*;
fn ranks(mut data: Vec<u64>) -> [u64; 3] {
    let mut s = Stats::default();
    s.finish(&mut data, Duration::ZERO);
    [s.p50_us, s.p95_us, s.p99_us]
}
#[test]
fn empty() {
    assert_eq!(ranks(vec![]), [0; 3]);
}
#[test]
fn singleton() {
    assert_eq!(ranks(vec![9]), [9; 3]);
}
#[test]
fn unsorted() {
    assert_eq!(ranks(vec![7, 1, 4, 2]), [2, 7, 7]);
}
#[test]
fn hundred() {
    assert_eq!(ranks((1..=100).rev().collect()), [50, 95, 99]);
}
#[test]
fn round_up() {
    assert_eq!(ranks((1..=101).collect()), [51, 96, 100]);
}
fn run(times: &[u64]) -> Samples {
    let mut s = Samples::default();
    for t in times {
        s.stats.packets_sent += 1;
        s.record(125000, *t)
    }
    s
}
#[test]
fn first_jitter() {
    assert_eq!(run(&[500]).stats.jitter_us, 0.);
}
#[test]
fn falling_transit() {
    assert_eq!(run(&[32, 0]).stats.jitter_us, 2.);
}
#[test]
fn decay() {
    assert_eq!(run(&[0, 32, 32]).stats.jitter_us, 1.875);
}
#[test]
fn throughput() {
    assert_eq!(
        Report::new(vec![run(&[1])], Duration::from_millis(500))
            .aggregate
            .throughput_mbps,
        2.
    );
}
#[test]
fn pooled() {
    let r = Report::new(
        vec![run(&[1, 1, 1]), run(&[100, 132])],
        Duration::from_secs(1),
    );
    assert_eq!(r.aggregate.p50_us, 1);
    assert_eq!(r.aggregate.jitter_us, 2. / 3.);
    assert_eq!(r.aggregate.bytes, 625000);
}
#[test]
fn lost_echo() {
    let mut s = run(&[1]);
    s.stats.packets_sent += 1;
    s.stats.errors += 1;
    let r = Report::new(vec![s], Duration::ZERO);
    assert_eq!(r.aggregate.loss(), 1);
    assert_eq!(r.aggregate.errors, 1);
    assert!(!r.ok());
}
