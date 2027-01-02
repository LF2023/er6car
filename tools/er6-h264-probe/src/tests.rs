use super::*;
use sample::{Writer, append, sample, slice, sps, pps};

fn has(r: &Report, code: &str) -> bool {
    r.issues.iter().any(|i| i.code == code)
}

fn add(d: &mut Vec<u8>, n: u32) {
    append(d, 0x41, &slice(0, 0, 0, n, false))
}

fn idr(d: &mut Vec<u8>) {
    append(d, 0x65, &slice(0, 2, 0, 0, true))
}

#[test]
fn three() {
    assert_eq!(starts(&[0, 0, 1, 9]).next(), Some((0, 3)))
}

#[test]
fn four() {
    assert_eq!(starts(&[0, 0, 0, 1, 9]).next(), Some((0, 4)))
}

#[test]
fn mixed() {
    let r = analyze(&[0, 0, 1, 9, 16, 0, 0, 0, 1, 6, 128, 0, 0]);
    assert_eq!((r.aud, r.sei), (1, 1))
}

#[test]
fn empty_unit() {
    assert!(has(&analyze(&[0, 0, 1, 0, 0, 1]), "empty_nal"))
}

#[test]
fn no_prefix() {
    assert!(has(&analyze(&[1, 2, 3]), "not_annex_b"))
}

#[test]
fn escapes() {
    for x in 0..=3 {
        assert_eq!(unescape(&[0, 0, 3, x]).unwrap(), [0, 0, x])
    }
}

#[test]
fn repeated_escapes() {
    assert_eq!(unescape(&[0, 0, 3, 0, 0, 3, 1]).unwrap(), [0, 0, 0, 0, 1])
}

#[test]
fn truncated_escape() {
    assert!(unescape(&[0, 0, 3]).is_err())
}

#[test]
fn invalid_escape() {
    assert!(unescape(&[0, 0, 3, 4]).is_err());
    assert!(unescape(&[0, 0, 2]).is_err())
}

#[test]
fn golomb() {
    let mut w = Writer::default();
    for x in [0, 1, 2, 3, u32::MAX] {
        w.ue(x)
    }

    let v = w.finish();
    let mut b = Bits::new(&v).unwrap();
    for x in [0, 1, 2, 3, u32::MAX] {
        assert_eq!(b.ue(), Ok(x))
    }
}

#[test]
fn signed() {
    let mut b = Bits::new(&[0b10100111]).unwrap();
    for x in [0, 1, -1] {
        assert_eq!(b.se(), Ok(x))
    }
}

#[test]
fn signed_overflow() {
    let mut w = Writer::default();
    w.ue(u32::MAX);
    assert!(Bits::new(&w.finish()).unwrap().se().is_err())
}

#[test]
fn long_prefix() {
    assert!(Bits::new(&[0, 0, 0, 0, 0, 128]).unwrap().ue().is_err())
}

#[test]
fn short_suffix() {
    assert!(Bits::new(&[0b00110000]).unwrap().ue().is_err())
}

#[test]
fn width_limit() {
    assert!(Bits::new(&[255; 6]).unwrap().read(33).is_err())
}

#[test]
fn baseline() {
    let s = headers::sps(&sps(60, 80, [0; 4])).unwrap();
    assert_eq!((s.width, s.height, s.profile_idc, s.level_idc, s.bit_depth_luma, s.chroma_format_idc), (960, 1280, 66, 40, 8, 1));
    assert_eq!(s.log2_max_pic_order_cnt_lsb_minus4, Some(0))
}

#[test]
fn crop() {
    let s = headers::sps(&sps(120, 68, [0, 0, 0, 4])).unwrap();
    assert_eq!((s.width, s.height), (1920, 1080))
}

#[test]
fn crop_overflow() {
    for c in [8, u32::MAX] {
        assert!(headers::sps(&sps(1, 1, [c, 1, 0, 0])).is_err())
    }
}

#[test]
fn high_interlaced() {
    let mut b = Writer::default();
    b.bits(8, 100);
    b.bits(8, 0);
    b.bits(8, 41);
    for x in [1, 2, 2, 2] {
        b.ue(x)
    }

    b.bits(2, 1);
    b.bits(8, 0);
    for x in [2, 1] {
        b.ue(x)
    }

    b.bits(1, 0);
    for x in [0, 0, 1, 1, 2] {
        b.ue(x)
    }

    b.bits(1, 0);
    b.ue(9);
    b.ue(4);
    b.bits(4, 3);
    for x in [1, 2, 1, 1] {
        b.ue(x)
    }

    b.bits(1, 0);
    let s = headers::sps(&b.finish()).unwrap();
    assert_eq!((s.width, s.height, s.chroma_format_idc, s.bit_depth_chroma, s.bit_depth_luma, s.pic_order_cnt_type), (154, 156, 2, 10, 10, 1));
    assert_eq!(s.log2_max_pic_order_cnt_lsb_minus4, None)
}

#[test]
fn pps_ids() {
    let p = headers::pps(&pps(255, 31)).unwrap();
    assert_eq!((p.pic_parameter_set_id, p.seq_parameter_set_id, p.entropy_coding_mode_flag), (255, 31, false))
}

#[test]
fn pps_limit() {
    assert!(headers::pps(&pps(256, 0)).is_err())
}

#[test]
fn idr_header() {
    let r = analyze(&sample());
    assert_eq!(r.risk, Risk::Low);
    let h = r.last_slice.unwrap();
    assert_eq!((h.frame_num, h.idr_pic_id, h.slice_type, h.nal_ref_idc, h.nal_unit_type), (0, Some(0), 2, 3, 5))
}

#[test]
fn refs() {
    let mut d = sample();
    add(&mut d, 1);
    append(&mut d, 1, &slice(0, 6, 0, 2, false));
    add(&mut d, 2);
    let r = analyze(&d);
    assert_eq!((r.non_ref, r.non_idr_ref, r.frames, r.risk), (1, 2, 4, Risk::Low))
}

#[test]
fn multislice() {
    let mut d = sample();
    append(&mut d, 0x65, &slice(12, 2, 0, 0, true));
    add(&mut d, 1);
    append(&mut d, 0x41, &slice(20, 0, 0, 1, false));
    idr(&mut d);
    let r = analyze(&d);
    assert_eq!((r.frames, r.slices, r.gop.min), (3, 5, 2))
}

#[test]
fn intervals() {
    let mut d = sample();
    add(&mut d, 1);
    idr(&mut d);
    add(&mut d, 1);
    add(&mut d, 2);
    idr(&mut d);
    let g = analyze(&d).gop;
    assert_eq!((g.min, g.max, g.avg()), (2, 3, Some(2.5)))
}

#[test]
fn incomplete_gop() {
    assert_eq!(analyze(&sample()).gop.avg(), None)
}

#[test]
fn wrap() {
    let mut d = sample();
    for i in 1..=16 {
        add(&mut d, i % 16)
    }

    assert_eq!(analyze(&d).risk, Risk::Low)
}

#[test]
fn gap() {
    let mut d = sample();
    let pos = d.len();
    add(&mut d, 3);
    let r = analyze(&d);
    let i = &r.issues[0];
    assert_eq!((i.code, i.frame, i.offset, i.risk), ("frame_num_gap", 2, pos, Risk::High))
}

#[test]
fn missing() {
    let r = analyze(&[]);
    for c in ["missing_sps", "missing_pps", "no_idr"] {
        assert!(has(&r, c))
    }
}

#[test]
fn unknown_pps() {
    let mut d = sample();
    append(&mut d, 1, &slice(0, 1, 7, 0, false));
    let r = analyze(&d);
    assert!(has(&r, "unknown_pps"));
    assert_eq!(r.issues[0].value, Some(7))
}

#[test]
fn unknown_sps() {
    let mut d = sample();
    append(&mut d, 0x68, &pps(0, 4));
    add(&mut d, 1);
    assert!(has(&analyze(&d), "unknown_sps"))
}

#[test]
fn early_inter() {
    for t in [0, 1, 5, 6] {
        let mut d = vec![];
        append(&mut d, 1, &slice(0, t, 0, 0, false));
        assert!(has(&analyze(&d), "inter_before_idr"))
    }
}

#[test]
fn changed() {
    let mut d = sample();
    append(&mut d, 0x67, &sps(40, 40, [0; 4]));
    let r = analyze(&d);
    assert_eq!(r.risk, Risk::Medium);
    assert!(has(&r, "resolution_change"))
}

#[test]
fn short_headers() {
    for (h, c) in [(0x67, "bad_sps"), (0x68, "bad_pps"), (0x41, "bad_slice")] {
        let mut d = sample();
        append(&mut d, h, &[128]);
        assert!(has(&analyze(&d), c))
    }
}

#[test]
fn truncations() {
    let d = sample();
    for i in 0..d.len() {
        let _ = analyze(&d[..i]).json();
    }
}

#[test]
fn capped() {
    let r = analyze(&[0, 0, 1].repeat(500));
    assert_eq!(r.issues.len(), 128);
    assert!(r.issue_count >= 500)
}

#[test]
fn exact_fit() {
    let f = Fit::new(960, 1280).unwrap();
    assert_eq!((f.width, f.height, f.left, f.top), (960, 1280, 0, 0));
    assert!(f.portrait && f.aligned16 && f.aligned2)
}

#[test]
fn wide_fit() {
    let f = Fit::new(1920, 1080).unwrap();
    assert_eq!((f.width, f.height, f.top, f.bottom), (960, 540, 370, 370));
    assert!(!f.portrait && !f.aligned16 && f.aligned2)
}

#[test]
fn tall_fit() {
    let f = Fit::new(9, 16).unwrap();
    assert_eq!((f.width, f.left, f.right), (720, 120, 120));
    assert!(!f.aligned2)
}

#[test]
fn fit_limits() {
    assert!(Fit::new(0, 1).is_none());
    assert_eq!(Fit::new(u32::MAX, 1).unwrap().height, 1)
}

#[test]
fn escape_json() {
    assert_eq!(report::quote("中\"\\\n\0"), r#""中\"\\\u000a\u0000""#)
}

#[test]
fn health() {
    assert!(selftest())
}

#[test]
fn truncated_vui() {
    let mut w = Writer::default();
    w.bits(8, 66);
    w.bits(8, 0);
    w.bits(8, 30);
    for _ in 0..5 {
        w.ue(0)
    }

    w.bits(1, 0);
    w.ue(0);
    w.ue(0);
    w.bits(4, 13);
    assert!(headers::sps(&w.finish()).is_err());
}

#[test]
fn cabac() {
    let mut b = Writer::default();
    b.ue(1);
    b.ue(0);
    b.bits(1, 1);
    assert!(headers::pps(&b.finish()).unwrap().entropy_coding_mode_flag)
}
