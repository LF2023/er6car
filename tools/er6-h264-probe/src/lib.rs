#![forbid(unsafe_code)]
mod bits;
mod headers;
mod report;
mod sample;

#[cfg(test)]
mod tests;
use bits::{Bits, Result, unescape};
pub use headers::{
    Sps, Pps, Slice
};
pub use report::{
    Report, Fit, Risk, Issue
};
pub use sample::selftest;

fn starts(data: &[u8]) -> impl Iterator<Item = (usize, usize)> + '_ {
    data.windows(3).enumerate().filter_map(move |(i, w)| {
        if w != [0, 0, 1] {
            return None;
        }

        Some((if i > 0 && data[i - 1] == 0 {
            i - 1
        } else {
            i
        }, i + 3))
    })
}

#[derive(Default)]
struct Analyzer {
    r: Report,
    sps: [Option<Sps>;32],
    pps: Vec<Option<Pps>>,
    prev_ref: Option<u32>,
    prev_idr: Option<usize>,
    boundary: bool,
    offset: usize,
}

impl Analyzer {
    fn warn(&mut self, code: &'static str, risk: Risk, id: Option<u32>) {
        self.r.issue(code, risk, self.offset, self.r.frames + 1, id)
    }

    fn nal(&mut self, bytes: &[u8]) -> Result<()> {
        let (&h, payload) = bytes.split_first().ok_or("empty_nal")?;
        let kind = h & 31;
        let reference = (h >> 5)&3;
        if h & 128 != 0 || kind == 0 || (matches!(kind, 5 | 7 | 8) && reference == 0) {
            return Err("bad_nal_header");
        }

        self.r.nals += 1;
        if matches!(kind, 6..=9) {
            self.boundary = true
        }

        match kind {
            7 => self.r.sps_count += 1, 8 => self.r.pps_count += 1, 6 => self.r.sei += 1, 9 => self.r.aud += 1,
            1 | 2 | 5 => self.r.slices += 1,
            _ => ()
        }

        if payload.is_empty() {
            return Err("truncated_nal");
        }

        let rbsp = unescape(payload)?;
        match kind {
            7 => {
                let s = headers::sps(&rbsp).map_err(|_| "bad_sps")?;
                if self.r.sps.is_some_and(|old| (old.width, old.height) != (s.width, s.height)) {
                    self.warn("resolution_change", Risk::Medium, Some(s.seq_parameter_set_id));
                }

                self.sps[s.seq_parameter_set_id as usize] = Some(s);
                self.r.sps = Some(s);
            }

            8 => {
                let p = headers::pps(&rbsp).map_err(|_| "bad_pps")?;
                if self.sps[p.seq_parameter_set_id as usize].is_none() {
                    self.warn("unknown_sps", Risk::High, Some(p.seq_parameter_set_id))
                }

                self.pps[p.pic_parameter_set_id as usize] = Some(p);
                self.r.pps = Some(p);
            }

            1 | 2 | 5 => self.picture(&rbsp, kind, reference).map_err(|_| "bad_slice")?,
            _ => ()
        }

        Ok(())
    }

    fn picture(&mut self, data: &[u8], kind: u8, reference: u8) -> Result<()> {
        let mut b = Bits::new(data)?;
        let head = (b.ue()?, b.bounded(9)?, b.bounded(255)?);
        if self.prev_idr.is_none() && kind != 5 && matches!(head.1 % 5, 0 | 1 | 3) {
            self.warn("inter_before_idr", Risk::High, None)
        }

        let Some(p) = self.pps[head.2 as usize] else {
            self.warn("unknown_pps", Risk::High, Some(head.2));
            return Ok(());
        };
        let Some(s) = self.sps[p.seq_parameter_set_id as usize] else {
            self.warn("unknown_sps", Risk::High, Some(p.seq_parameter_set_id));
            return Ok(());
        };
        let cur = headers::slice(&mut b, &s, head, reference, kind)?;
        if kind == 5 && (cur.frame_num != 0 || !matches!(cur.slice_type % 5, 2 | 4)) {
            return Err("invalid_idr");
        }

        let previous = self.r.last_slice.replace(cur);
        if !self.boundary && cur.first_mb_in_slice != 0 && previous.is_some_and(|x|
        x.frame_num == cur.frame_num && x.pic_parameter_set_id == cur.pic_parameter_set_id &&
        x.idr_pic_id == cur.idr_pic_id && x.field_pic_flag == cur.field_pic_flag &&
        x.bottom_field_flag == cur.bottom_field_flag && (x.nal_ref_idc == 0) == (reference == 0)) {
            return Ok(());
        }

        self.boundary = false;
        if kind == 5 {
            self.r.idr += 1;
            if let Some(i) = self.prev_idr.replace(self.r.frames) {
                self.r.gop.push(self.r.frames - i)
            }
        } else if reference != 0 {
            self.r.non_idr_ref += 1;
            if let Some(prev) = self.prev_ref {
                let modulus = 1u32 << (4 + s.log2_max_frame_num_minus4);
                let paired = cur.field_pic_flag && previous.is_some_and(|x| x.field_pic_flag && x.bottom_field_flag != cur.bottom_field_flag && x.frame_num == cur.frame_num);
                if !paired && cur.frame_num != (prev + 1) % modulus {
                    self.warn("frame_num_gap", Risk::High, Some(cur.frame_num))
                }
            }
        } else {
            self.r.non_ref += 1
        }

        if reference != 0 {
            self.prev_ref = Some(cur.frame_num)
        }

        self.r.frames += 1;
        Ok(())
    }
}

pub fn analyze(data: &[u8]) -> Report {
    let mut a = Analyzer {
        pps: vec![None; 256], ..Default::default()
    };
    let mut it = starts(data).peekable();
    if let Some(&(offset, _)) = it.peek() {
        if data[..offset].iter().any(|&b|b != 0) {
            a.warn("leading_garbage", Risk::Medium, None)
        }
    } else {
        a.warn("not_annex_b", Risk::High, None)
    }

    while let Some((offset, start)) = it.next() {
        let mut end = it.peek().map_or(data.len(), |x| x.0);
        while end > start && data[end - 1] == 0 {
            end -= 1
        }

        a.offset = offset;
        if let Err(code) = a.nal(&data[start..end]) {
            a.warn(code, Risk::High, None);
            a.boundary = true;
        }
    }

    for (missing, code) in [(a.r.sps.is_none(), "missing_sps"), (a.r.pps.is_none(), "missing_pps"), (a.r.idr == 0, "no_idr")] {
        if missing {
            a.r.issue(code, Risk::High, data.len(), a.r.frames + 1, None)
        }
    }

    a.r
}
