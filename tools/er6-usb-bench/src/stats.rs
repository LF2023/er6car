use std::time::Duration;

#[derive(Default, Debug)]
pub struct Stats {
    pub bytes: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub errors: u64,
    pub throughput_mbps: f64,
    pub jitter_us: f64,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
}

pub struct Report {
    pub channels: Vec<Stats>,
    pub aggregate: Stats,
}

#[derive(Default)]
pub(crate) struct Samples {
    pub stats: Stats,
    rtts: Vec<u64>,
}

impl Samples {
    pub fn record(&mut self, bytes: usize, rtt: u64) {
        // Change in transit time equals arrival spacing minus send spacing.
        if let Some(last) = self.rtts.last() {
            let j = &mut self.stats.jitter_us;
            *j += (last.abs_diff(rtt) as f64 - *j) / 16.0;
        }
        self.rtts.push(rtt);
        self.stats.packets_received += 1;
        self.stats.bytes += bytes as u64;
    }
}

impl Stats {
    pub fn loss(&self) -> u64 {
        self.packets_sent.saturating_sub(self.packets_received)
    }
    fn finish(&mut self, samples: &mut [u64], elapsed: Duration) {
        samples.sort_unstable();
        let rank = |p: usize| {
            if samples.is_empty() {
                0
            } else {
                samples[(samples.len() * p - 1) / 100]
            }
        };
        [self.p50_us, self.p95_us, self.p99_us] = [rank(50), rank(95), rank(99)];
        if !elapsed.is_zero() {
            self.throughput_mbps = self.bytes as f64 * 8.0 / elapsed.as_secs_f64() / 1e6;
        }
    }
    fn fields(&self) -> String {
        format!(
            r#""bytes":{},"throughput_mbps":{:.6},"packets_sent":{},"packets_received":{},"loss":{},"errors":{},"jitter_us":{:.6},"p50_us":{},"p95_us":{},"p99_us":{}"#,
            self.bytes,
            self.throughput_mbps,
            self.packets_sent,
            self.packets_received,
            self.loss(),
            self.errors,
            self.jitter_us,
            self.p50_us,
            self.p95_us,
            self.p99_us
        )
    }
}

impl Report {
    pub(crate) fn new(runs: Vec<Samples>, elapsed: Duration) -> Self {
        let mut total = Samples::default();
        let mut channels = Vec::new();
        let mut pairs = 0;
        for Samples {
            mut stats,
            mut rtts,
        } in runs
        {
            stats.finish(&mut rtts, elapsed);
            let n = stats.packets_received.saturating_sub(1);
            pairs += n;
            total.stats.jitter_us += stats.jitter_us * n as f64;
            total.stats.bytes += stats.bytes;
            total.stats.errors += stats.errors;
            total.stats.packets_sent += stats.packets_sent;
            total.stats.packets_received += stats.packets_received;
            total.rtts.append(&mut rtts);
            channels.push(stats);
        }
        total.stats.jitter_us /= pairs.max(1) as f64;
        total.stats.finish(&mut total.rtts, elapsed);
        Self {
            channels,
            aggregate: total.stats,
        }
    }
    pub fn ok(&self) -> bool {
        self.aggregate.errors == 0
            && self.aggregate.loss() == 0
            && self.channels.len() == 4
            && self.channels.iter().all(|s| s.packets_received > 0)
    }
    pub fn json(&self) -> String {
        let rows = self
            .channels
            .iter()
            .enumerate()
            .map(|(i, s)| format!(r#"{{"port":{},{}}}"#, 4005 + i, s.fields()))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"ok":{},"channels":[{}],"aggregate":{{{}}}}}"#,
            self.ok(),
            rows,
            self.aggregate.fields()
        )
    }
}
#[cfg(test)]
mod tests;
