use crate::{analyze, Risk};
// Synthetic header-only fixtures. No input payload is included in reports.

#[derive(Default)]
pub(crate) struct Writer(Vec<bool>);
impl Writer {
    pub fn bits(&mut self, n: u32, x: u32) {
        for i in (0..n).rev() {
            self.0.push(x&(1 << i) != 0)
        }
    }

    pub fn ue(&mut self, x: u32) {
        let v = u64::from(x) + 1;
        let n = 63 - v.leading_zeros();
        self.bits(n, 0);
        self.0.push(true);
        self.bits(n, v as u32)
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.0.push(true);
        self.0.chunks(8).map(|c| c.iter().enumerate().fold(0, |a, (i, &b)|a| (u8::from(b) << (7 - i)))).collect()
    }
}

pub(crate) fn sps(w: u32, h: u32, crop: [u32; 4]) -> Vec<u8> {
    let mut b = Writer::default();
    b.bits(8, 66);
    b.bits(8, 0);
    b.bits(8, 40);
    for v in [0, 0, 0, 0, 2] {
        b.ue(v)
    }

    b.bits(1, 0);
    b.ue(w - 1);
    b.ue(h - 1);
    b.bits(2, 3);
    b.bits(1, u32::from(crop != [0; 4]));
    if crop != [0; 4] {
        for v in crop {
            b.ue(v)
        }
    }

    b.bits(1, 0);
    b.finish()
}

pub(crate) fn pps(p: u32, s: u32) -> Vec<u8> {
    let mut b = Writer::default();
    b.ue(p);
    b.ue(s);
    b.bits(1, 0);
    b.bits(1, 0);
    for _ in 0..3 {
        b.ue(0)
    }

    b.bits(3, 0);
    for _ in 0..3 {
        b.ue(0)
    }

    b.bits(3, 4);
    b.finish()
}

pub(crate) fn slice(mb: u32, t: u32, p: u32, n: u32, idr: bool) -> Vec<u8> {
    let mut b = Writer::default();
    b.ue(mb);
    b.ue(t);
    b.ue(p);
    b.bits(4, n);
    if idr {
        b.ue(0)
    }

    b.bits(4, n);
    b.finish()
}

pub(crate) fn append(out: &mut Vec<u8>, h: u8, data: &[u8]) {
    out.extend([0, 0, 0, 1, h]);
    let mut zeros = 0;
    for &v in data {
        if zeros == 2 && v <= 3 {
            out.push(3);
            zeros = 0
        }

        out.push(v);
        zeros = if v == 0 {
            zeros + 1
        } else {
            0
        };
    }
}

pub(crate) fn sample() -> Vec<u8> {
    let mut out = Vec::new();
    append(&mut out, 0x67, &sps(60, 80, [0; 4]));
    append(&mut out, 0x68, &pps(0, 0));
    append(&mut out, 0x65, &slice(0, 2, 0, 0, true));
    out
}

pub fn selftest() -> bool {
    let mut bytes = sample();
    append(&mut bytes, 0x41, &slice(0, 0, 0, 1, false));
    append(&mut bytes, 0x01, &slice(0, 1, 0, 2, false));
    append(&mut bytes, 0x65, &slice(0, 2, 0, 0, true));
    let r = analyze(&bytes);
    r.risk == Risk::Low && r.frames == 4 && r.idr == 2 && r.gop.avg() == Some(3.0)
    && r.sps.is_some_and(|s| (s.width, s.height) == (960, 1280)) && analyze(&[]).risk == Risk::High
}
