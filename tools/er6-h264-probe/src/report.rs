use crate::{Sps, Pps, Slice};
use std::fmt::Write;
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\0'..='\x1f' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c)
        }
    }

    out.push('"');
    out
}

#[derive(Debug, PartialEq, Eq)]
pub struct Fit {
    pub width: u32,
    pub height: u32,
    pub left: u32,
    pub right: u32,
    pub top: u32,
    pub bottom: u32,
    pub portrait: bool,
    pub aligned16: bool,
    pub aligned2: bool
}

impl Fit {
    pub fn new(w: u32, h: u32) -> Option<Self> {
        if w == 0 || h == 0 {
            return None;
        }

        let (x, y) = (u64::from(w), u64::from(h));
        let (width, height) = if x * 1280 >= y * 960 {
            (960, ((960 * y + x / 2) / x).max(1) as u32)
        }
        else {
            (((1280 * x + y / 2) / y).max(1) as u32, 1280)
        };
        let left = (960 - width) / 2;
        let top = (1280 - height) / 2;
        Some(Self {
            width, height, left, right: 960 - width - left, top, bottom: 1280 - height - top, portrait: w<h, aligned16: (w|h)&15 == 0, aligned2: (w|h)&1 == 0
        })
    }

    fn json(&self) -> String {
        format!(r#"{{"target":[960,1280],"width":{},"height":{},"left":{},"right":{},"top":{},"bottom":{},"portrait":{},"aligned16":{},"aligned2":{},"scaled_aligned16":{},"scaled_aligned2":{}}}"#, self.width, self.height, self.left, self.right, self.top, self.bottom, self.portrait, self.aligned16, self.aligned2, (self.width|self.height)&15 == 0, (self.width|self.height)&1 == 0)
    }
}

#[derive(Debug, Default, PartialOrd, Ord, PartialEq, Eq, Clone, Copy)]
pub enum Risk {

    #[default]
    Low, Medium, High
}

impl Risk {
    fn name(self) -> &'static str {
        match self {
            Self::Low => "low", Self::Medium => "medium", Self::High => "high"
        }
    }
}

#[derive(Debug)]
pub struct Issue {
    pub code: &'static str,
    pub risk: Risk,
    pub offset: usize,
    pub frame: usize,
    pub value: Option<u32>
}

#[derive(Default, Debug)]
pub struct Gop {
    pub count: usize,
    pub min: usize,
    pub max: usize, sum: usize
}

impl Gop {
    pub(crate) fn push(&mut self, d: usize) {
        if self.count == 0 || d<self.min {
            self.min = d
        }

        self.max = self.max.max(d);
        self.sum += d;
        self.count += 1;
    }

    pub fn avg(&self) -> Option<f64> {
        (self.count != 0).then(|| self.sum as f64 / self.count as f64)
    }

    fn json(&self) -> String {
        match self.avg() {
            Some(avg) => format!(r#"{{"count":{},"min":{},"max":{},"avg":{avg}}}"#, self.count, self.min, self.max),
            None => r#"{"count":0,"min":null,"max":null,"avg":null}"#.into()
        }
    }
}

#[derive(Default, Debug)]
pub struct Report {
    pub nals: usize,
    pub sps_count: usize,
    pub pps_count: usize,
    pub sei: usize,
    pub aud: usize,
    pub slices: usize,
    pub frames: usize,
    pub idr: usize,
    pub non_idr_ref: usize,
    pub non_ref: usize,
    pub sps: Option<Sps>,
    pub pps: Option<Pps>,
    pub last_slice: Option<Slice>,
    pub gop: Gop,
    pub risk: Risk,
    pub issues: Vec<Issue>,
    pub issue_count: usize
}

impl Report {
    pub(crate) fn issue(&mut self, code: &'static str, risk: Risk, offset: usize, frame: usize, value: Option<u32>) {
        self.risk = self.risk.max(risk);
        self.issue_count += 1;
        if self.issues.len() < 128 {
            self.issues.push(Issue {
                code, risk, offset, frame, value
            })
        }
    }

    pub fn json(&self) -> String {
        let issues = self.issues.iter().map(|i| format!(r#"{{"code":{},"risk":"{}","offset":{},"frame":{},"value":{}}}"#, quote(i.code), i.risk.name(), i.offset, i.frame, i.value.map_or_else(|| "null".into(), |v| v.to_string()))).collect::<Vec<_>>().join(",");
        let null = || "null".to_string();
        let fit = self.sps.and_then(|s| Fit::new(s.width, s.height)).map_or_else(null, |f| f.json());
        format!(concat!(r#"{{"risk":"{}","counts":{{"nals":{},"sps":{},"pps":{},"sei":{},"aud":{},"slices":{},"frames":{},"idr":{},"non_idr_ref":{},"non_ref":{}}},"#,
        r#""gop":{},"sps":{},"pps":{},"last_slice":{},"er6":{},"issue_count":{},"issues":[{}]}}"#),
        self.risk.name(), self.nals, self.sps_count, self.pps_count, self.sei, self.aud, self.slices, self.frames, self.idr, self.non_idr_ref, self.non_ref, self.gop.json(),
        self.sps.map_or_else(null, |x| x.json()), self.pps.map_or_else(null, |x| x.json()), self.last_slice.map_or_else(null, |x| x.json()), fit, self.issue_count, issues)
    }
}
