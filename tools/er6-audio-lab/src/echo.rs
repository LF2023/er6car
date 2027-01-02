#[derive(Debug)]
pub struct Echo {
    pub delay_ms: f64,
    pub strength: f64,
}

#[derive(Clone, Copy, Default)]
struct Complex(f64, f64);

impl Complex {
    fn product(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}

// Radix-2 FFT, with inverse scaling applied by the caller.
fn fft(a: &mut [Complex], inverse: bool) {
    let n = a.len();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        if i < j {
            a.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        let angle = std::f64::consts::TAU / size as f64 * if inverse { 1.0 } else { -1.0 };
        let step = Complex(angle.cos(), angle.sin());
        for block in a.chunks_exact_mut(size) {
            let (left, right) = block.split_at_mut(size / 2);
            let mut phase = Complex(1.0, 0.0);
            for (x, y) in left.iter_mut().zip(right) {
                let t = y.product(phase);
                *y = Complex(x.0 - t.0, x.1 - t.1);
                *x = Complex(x.0 + t.0, x.1 + t.1);
                phase = phase.product(step);
            }
        }
        size *= 2;
    }
}

#[derive(Default)]
struct Moments {
    sum: f64,
    squares: f64,
}

impl Moments {
    fn add(&mut self, s: i16, sign: f64) {
        let x = f64::from(s);
        self.sum += sign * x;
        self.squares += sign * x * x;
    }

    fn energy(&self, n: f64) -> f64 {
        (self.squares - self.sum * self.sum / n).max(0.0)
    }
}

/// Absolute Pearson correlation on each actual overlap.
pub fn estimate(reference: &[i16], mic: &[i16], rate: u32) -> Result<Echo, &'static str> {
    if !matches!(rate, 8000 | 16000 | 44100 | 48000) {
        return Err("unsupported sample rate");
    }
    let common = reference.len().min(mic.len());
    let minimum = rate as usize / 50;
    if common < minimum {
        return Err("echo requires at least 20 ms");
    }
    let limit = (rate as usize / 4).min(mic.len() - minimum);
    // Only positive lags are needed, so this padding prevents circular wrap.
    let n = (common + limit).checked_next_power_of_two().ok_or("track too long")?;
    let mut a = Vec::new();
    let mut b = Vec::new();
    for buf in [&mut a, &mut b] {
        buf.try_reserve_exact(n).map_err(|_| "track too long")?;
        buf.resize(n, Complex::default());
    }
    let mut x = Moments::default();
    let mut y = Moments::default();
    for i in 0..common {
        a[i].0 = f64::from(reference[i]);
        x.add(reference[i], 1.0);
        y.add(mic[i], 1.0);
    }
    for (v, &s) in b.iter_mut().zip(mic).take(common + limit) {
        v.0 = f64::from(s);
    }
    fft(&mut a, false);
    fft(&mut b, false);
    for (v, w) in a.iter_mut().zip(b) {
        *v = Complex(v.0, -v.1).product(w);
    }
    fft(&mut a, true);
    let mut best = Echo { delay_ms: 0.0, strength: 0.0 };
    let mut len = common;
    for lag in 0..=limit {
        if lag > 0 {
            y.add(mic[lag - 1], -1.0);
            if lag + len <= mic.len() {
                y.add(mic[lag + len - 1], 1.0);
            } else {
                len -= 1;
                x.add(reference[len], -1.0);
            }
        }
        let count = len as f64;
        let norm = (x.energy(count) * y.energy(count)).sqrt();
        if norm > 0.0 {
            let covariance = a[lag].0 / n as f64 - x.sum * y.sum / count;
            let strength = (covariance.abs() / norm).min(1.0);
            if strength > best.strength + 1e-10 {
                best = Echo { delay_ms: lag as f64 * 1000.0 / rate as f64, strength };
            }
        }
    }
    Ok(best)
}
