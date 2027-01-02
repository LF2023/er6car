use crate::compositor::*;
use crate::evdev::*;
use crate::yuv::*;
use crate::Error;

fn color(matrix: Matrix, yuv: [u8; 3], bgr: [u8; 3]) {
    let [y, u, v] = yuv;
    for format in [Format::Nv12, Format::Yuv420p] {
        let mut frame = [0; 32];
        let mut src = [y; 12];
        src[8..].copy_from_slice(&match format {
            Format::Nv12 => [u, v, u, v],
            Format::Yuv420p => [u, u, v, v],
        });
        convert(4, 2, format, matrix, &src, &mut frame).unwrap();
        for p in frame.chunks_exact(4) {
            for c in 0..3 {
                assert!((i16::from(p[c]) - i16::from(bgr[c])).abs() <= 2, "{:?}", p);
            }
            assert_eq!(p[3], 255);
        }
    }
}

#[test]
fn bt601_black() {
    color(Matrix::Bt601, [16, 128, 128], [0, 0, 0]);
}

#[test]
fn bt601_white() {
    color(Matrix::Bt601, [235, 128, 128], [255, 255, 255]);
}

#[test]
fn bt601_red() {
    color(Matrix::Bt601, [81, 90, 240], [0, 0, 255]);
}

#[test]
fn bt601_green() {
    color(Matrix::Bt601, [145, 54, 34], [0, 255, 0]);
}

#[test]
fn bt601_blue() {
    color(Matrix::Bt601, [41, 240, 110], [255, 0, 0]);
}

#[test]
fn bt709_black() {
    color(Matrix::Bt709, [16, 128, 128], [0, 0, 0]);
}

#[test]
fn bt709_white() {
    color(Matrix::Bt709, [235, 128, 128], [255, 255, 255]);
}

#[test]
fn bt709_red() {
    color(Matrix::Bt709, [63, 102, 240], [0, 0, 255]);
}

#[test]
fn bt709_green() {
    color(Matrix::Bt709, [173, 42, 26], [0, 255, 0]);
}

#[test]
fn bt709_blue() {
    color(Matrix::Bt709, [32, 240, 118], [255, 0, 0]);
}

#[test]
fn chroma_quadrants() {
    let mut nv = [128; 24];
    nv[16..].copy_from_slice(&[16, 128, 240, 128, 128, 16, 128, 240]);
    let mut planar = [128; 24];
    planar[16..].copy_from_slice(&[16, 240, 128, 128, 128, 128, 16, 240]);
    let mut a = [0; 64];
    let mut b = [0; 64];
    convert(4, 4, Format::Nv12, Matrix::Bt601, &nv, &mut a).unwrap();
    convert(4, 4, Format::Yuv420p, Matrix::Bt601, &planar, &mut b).unwrap();
    assert_eq!(a, b);
    assert_eq!((a[0], a[8], a[34], a[42]), (0, 255, 0, 255));
}

#[test]
fn odd_sizes() {
    for (w, h) in [(1, 2), (2, 3), (3, 3)] {
        assert_eq!(convert(w, h, Format::Nv12, Matrix::Bt601, &[], &mut []), Err(Error::Dimensions));
    }
}

#[test]
fn empty_or_oversize() {
    for (w, h) in [(0, 2), (2, 0), (1922, 2), (2, 1922), (usize::MAX, usize::MAX)] {
        assert_eq!(convert(w, h, Format::Yuv420p, Matrix::Bt709, &[], &mut []), Err(Error::Dimensions));
    }
}

#[test]
fn exact_input_required() {
    for n in [0, 5, 7] {
        let mut dst = [19; 16];
        assert_eq!(convert(2, 2, Format::Nv12, Matrix::Bt601, &vec![0; n], &mut dst), Err(Error::Length));
        assert_eq!(dst, [19; 16]);
    }
}

#[test]
fn exact_output_required() {
    for n in [15, 17] {
        assert_eq!(convert(2, 2, Format::Yuv420p, Matrix::Bt709, &[0; 6], &mut vec![0; n]), Err(Error::Length));
    }
}

#[test]
fn safe_area() {
    assert_eq!(Rect::insets(80, 120).unwrap(), Rect::default());
    assert_eq!(Rect::default().xywh(), (0, 80, 960, 1080));
}

#[test]
fn widescreen() {
    assert_eq!(Rect::default().fit(1920, 1080).unwrap().xywh(), (0, 350, 960, 540));
}

#[test]
fn classic() {
    assert_eq!(Rect::default().fit(640, 480).unwrap().xywh(), (0, 260, 960, 720));
}

#[test]
fn portrait() {
    assert_eq!(Rect::default().fit(720, 960).unwrap().xywh(), (75, 80, 810, 1080));
}

#[test]
fn extreme_ratios() {
    assert_eq!(Rect::default().fit(1, 1920).unwrap().xywh(), (479, 80, 1, 1080));
    assert_eq!(Rect::default().fit(1920, 1).unwrap().xywh(), (0, 619, 960, 1));
}

#[test]
fn invalid_viewport() {
    assert!(Rect::insets(80, 1200).is_err());
    assert!(Rect::insets(usize::MAX, 0).is_err());
    assert!(Rect::new(959, 0, usize::MAX, 1).is_err());
    assert!(Rect::new(0, 0, 0, 1).is_err());
}

#[test]
fn invalid_blit_is_atomic() {
    let mut canvas = vec![37; CANVAS_BYTES];
    let safe = Rect::default();
    assert_eq!(blit(&[0; 3], 1, 1, &mut canvas, safe, Filter::Nearest), Err(Error::Length));
    assert_eq!(blit(&[0; 4], 1, 1, &mut canvas[1..], safe, Filter::Bilinear), Err(Error::Length));
    assert_eq!(blit(&[], 0, 1, &mut canvas, safe, Filter::Nearest), Err(Error::Dimensions));
    assert!(canvas.iter().all(|&v| v == 37));
}

fn check_canvas(filter: Filter, w: usize, h: usize, bounds: (usize, usize, usize, usize)) {
    let mut canvas = vec![61; CANVAS_BYTES];
    let src = [3, 9, 17, 255].repeat(w * h);
    blit(&src, w, h, &mut canvas, Rect::default(), filter).unwrap();
    let (left, top, right, bottom) = bounds;
    for (i, pixel) in canvas.chunks_exact(4).enumerate() {
        let (x, y) = (i % WIDTH, i / WIDTH);
        let expected = if !(80..1160).contains(&y) {
            [61; 4]
        } else if (left..right).contains(&x) && (top..bottom).contains(&y) {
            [3, 9, 17, 255]
        } else {
            [0, 0, 0, 255]
        };
        assert_eq!(pixel, expected, "x={} y={}", x, y);
    }
}

#[test]
fn nearest_native_bars_and_letterbox() {
    check_canvas(Filter::Nearest, 16, 9, (0, 350, 960, 890));
}

#[test]
fn bilinear_native_bars_and_pillarbox() {
    check_canvas(Filter::Bilinear, 3, 4, (75, 80, 885, 1160));
}

fn scaled(filter: Filter) -> Vec<u8> {
    let mut canvas = vec![22; CANVAS_BYTES];
    let safe = Rect::new(10, 20, 3, 3).unwrap();
    let src = [0, 0, 0, 255, 40, 0, 0, 255, 80, 0, 0, 255, 120, 0, 0, 255];
    blit(&src, 2, 2, &mut canvas, safe, filter).unwrap();
    let i = (20 * WIDTH + 10) * 4;
    assert_eq!(canvas[i - 1], 22);
    assert_eq!(canvas[i + 12], 22);
    (0..9).map(|k| canvas[i + (k / 3 * WIDTH + k % 3) * 4]).collect()
}

#[test]
fn bilinear_weights() {
    assert_eq!(scaled(Filter::Bilinear), [0, 20, 40, 40, 60, 80, 80, 100, 120]);
}

#[test]
fn nearest_centers() {
    assert_eq!(scaled(Filter::Nearest), [0, 40, 40, 80, 120, 120, 80, 120, 120]);
}

fn calibration() -> Calibration {
    Calibration::new((0, 959), (0, 1279), Rect::default()).unwrap()
}

fn raw(code: u16, v: i32) -> [u8; 16] {
    let mut b = [0; 16];
    b[8..10].copy_from_slice(&EV_ABS.to_le_bytes());
    b[10..12].copy_from_slice(&code.to_le_bytes());
    b[12..].copy_from_slice(&v.to_le_bytes());
    b
}

const SYNC: [u8; 16] = [0; 16];

fn down(y: i32) -> Vec<u8> {
    [
        raw(ABS_MT_TRACKING_ID, 42),
        raw(ABS_MT_POSITION_X, 0),
        raw(ABS_MT_POSITION_Y, y),
        SYNC,
    ].concat()
}

fn decode(bytes: &[u8], chunk: usize) -> Vec<Touch> {
    let mut d = Decoder::new(calibration());
    let mut out = Vec::new();
    for part in bytes.chunks(chunk) {
        d.feed(part, |t| out.push(t)).unwrap();
    }
    d.finish().unwrap();
    out
}

#[test]
fn arm32_little_endian() {
    let b = [4, 3, 2, 1, 255, 1, 0, 0, 3, 0, 57, 0, 255, 255, 255, 255];
    assert_eq!(InputEvent::decode(&b).unwrap(), InputEvent {
        tv_sec: 0x01020304, tv_usec: 511, ev_type: EV_ABS, code: ABS_MT_TRACKING_ID, value: -1,
    });
}

#[test]
fn reject_wrong_record_size() {
    assert_eq!(InputEvent::decode(&[0; 15]), Err(Error::Length));
    assert_eq!(InputEvent::decode(&[0; 24]), Err(Error::Length));
}

#[test]
fn fragmented_down_move_up() {
    let mut bytes = down(80);
    bytes.extend([raw(ABS_MT_POSITION_X, 959), raw(ABS_MT_POSITION_Y, 1159), SYNC,
        raw(ABS_MT_TRACKING_ID, -1), SYNC].concat());
    for chunk in [1, 7, 16, 31, 1024] {
        assert_eq!(decode(&bytes, chunk), [
            Touch { slot: 0, id: 42, phase: Phase::Down, x: 0, y: 0 },
            Touch { slot: 0, id: 42, phase: Phase::Move, x: 10000, y: 10000 },
            Touch { slot: 0, id: 42, phase: Phase::Up, x: 10000, y: 10000 },
        ]);
    }
}

#[test]
fn independent_slots() {
    let mut bytes = down(80);
    bytes.extend([raw(ABS_MT_SLOT, 1), raw(ABS_MT_TRACKING_ID, 5),
        raw(ABS_MT_POSITION_X, 959), raw(ABS_MT_POSITION_Y, 1159),
        raw(ABS_MT_SLOT, 0), raw(ABS_MT_POSITION_X, 959), SYNC,
        raw(ABS_MT_TRACKING_ID, -1), SYNC,
        raw(ABS_MT_SLOT, 1), raw(ABS_MT_POSITION_Y, 80), SYNC].concat());
    let events = decode(&bytes, 19);
    assert_eq!(events.len(), 5);
    assert_eq!((events[1].slot, events[1].phase), (0, Phase::Move));
    assert_eq!((events[2].slot, events[2].id, events[2].y), (1, 5, 10000));
    assert_eq!((events[3].id, events[3].phase), (42, Phase::Up));
    assert_eq!((events[4].id, events[4].phase, events[4].y), (5, Phase::Move, 0));
}

#[test]
fn bar_origin_stays_blocked() {
    for y in [0, 79, 1160, 1279] {
        let mut bytes = down(y);
        bytes.extend([raw(ABS_MT_POSITION_Y, 500), SYNC, raw(ABS_MT_TRACKING_ID, -1), SYNC].concat());
        assert!(decode(&bytes, 8).is_empty());
    }
}

#[test]
fn exiting_releases_once() {
    let mut bytes = down(1159);
    bytes.extend([raw(ABS_MT_POSITION_Y, 1160), SYNC, raw(ABS_MT_POSITION_Y, 80), SYNC,
        raw(ABS_MT_TRACKING_ID, -1), SYNC].concat());
    let events = decode(&bytes, 13);
    assert_eq!(events.len(), 2);
    assert_eq!((events[1].phase, events[1].y), (Phase::Up, 10000));
}

#[test]
fn slot_replacement() {
    let mut bytes = down(80);
    bytes.extend([raw(ABS_MT_TRACKING_ID, 7), SYNC].concat());
    let events = decode(&bytes, 100);
    assert_eq!(events.len(), 3);
    assert_eq!((events[1].phase, events[1].id), (Phase::Up, 42));
    assert_eq!((events[2].phase, events[2].id), (Phase::Down, 7));
}

#[test]
fn missing_axis_and_duplicate_sync() {
    let bytes = [raw(ABS_MT_TRACKING_ID, 1), raw(ABS_MT_POSITION_X, 1), SYNC,
        raw(ABS_MT_POSITION_Y, 80), SYNC, SYNC].concat();
    assert_eq!(decode(&bytes, 17).len(), 1);
    assert!(decode(&bytes[..48], 5).is_empty());
}

#[test]
fn partial_record_or_missing_sync() {
    let bytes = down(80);
    for n in 1..bytes.len() {
        let mut d = Decoder::new(calibration());
        d.feed(&bytes[..n], |_| panic!("premature touch")).unwrap();
        assert_eq!(d.finish(), Err(Error::Truncated));
    }
}

#[test]
fn bad_slot_closes_decoder() {
    for slot in [-1, 32, i32::MAX] {
        let mut d = Decoder::new(calibration());
        assert_eq!(d.feed(&raw(ABS_MT_SLOT, slot), |_| {}), Err(Error::InvalidSlot));
        assert_eq!(d.feed(&down(80), |_| {}), Err(Error::Closed));
    }
}

#[test]
fn invalid_tracking_id() {
    let mut d = Decoder::new(calibration());
    assert_eq!(d.feed(&raw(ABS_MT_TRACKING_ID, -2), |_| {}), Err(Error::InvalidTrackingId));
}

#[test]
fn dropped_sync_discards_pending() {
    let mut bytes = down(80);
    bytes[58] = 3;
    let mut d = Decoder::new(calibration());
    assert_eq!(d.feed(&bytes, |_| panic!("unexpected touch")), Err(Error::SyncLost));
    assert_eq!(d.finish(), Err(Error::Closed));
}

#[test]
fn reversed_raw_axes() {
    let c = Calibration::new((4095, 0), (2558, 0), Rect::default()).unwrap();
    assert_eq!(c.map(4095, 2398), Some((0, 0)));
    assert_eq!(c.map(0, 240), Some((10000, 10000)));
    assert_eq!(c.map(-1, 240), None);
}

#[test]
fn extreme_calibration() {
    let c = Calibration::new((i32::MIN, i32::MAX), (0, 1279), Rect::default()).unwrap();
    assert_eq!(c.map(i32::MAX, 80), Some((10000, 0)));
    assert!(Calibration::new((0, 0), (0, 1), Rect::default()).is_err());
    assert!(Calibration::new((0, 1), (1, 1), Rect::default()).is_err());
}

#[test]
fn reject_letterbox() {
    let target = Rect::default().fit(16, 9).unwrap();
    let c = Calibration::new((0, 959), (0, 1279), target).unwrap();
    assert_eq!(c.map(0, 349), None);
    assert_eq!(c.map(0, 350), Some((0, 0)));
    assert_eq!(c.map(959, 889), Some((10000, 10000)));
    assert_eq!(c.map(959, 890), None);
}
