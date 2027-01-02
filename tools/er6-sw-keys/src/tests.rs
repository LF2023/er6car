use super::*;
use Gesture::*;

fn raw(sec: u32, us: u32, kind: u16, code: u16, value: i32) -> Vec<u8> {
    let mut bytes = sec.to_le_bytes().to_vec();
    bytes.extend(us.to_le_bytes());
    bytes.extend(kind.to_le_bytes());
    bytes.extend(code.to_le_bytes());
    bytes.extend(value.to_le_bytes());
    bytes
}

fn stream(edges: &[(u32, u16, i32)], cfg: &Config) -> Report {
    let bytes: Vec<_> = edges.iter().flat_map(|&(ms, code, v)| {
        raw(ms / 1000, ms % 1000 * 1000, EV_KEY, code, v)
    }).collect();
    replay(&bytes, cfg)
}

fn keys(edges: &[(u32, i32)]) -> Report {
    let edges: Vec<_> = edges.iter().map(|&(ms, v)| (ms, 163, v)).collect();
    stream(&edges, &Config::default())
}

#[test]
fn little_endian_signed() {
    let e = decode(&[1,2,0,0, 4,1,0,0, 1,0, 70,2, 254,255,255,255]).unwrap();
    assert_eq!(e, InputEvent { tv_sec: 513, tv_usec: 260, ev_type: 1, code: 582, value: -2 });
}

#[test]
fn exact_length() {
    for n in [0, 15, 17, 32] {
        assert_eq!(decode(&vec![0; n]), Err(DecodeError::Length));
    }
}

#[test]
fn partial_tail() {
    for n in 1..16 {
        let s = replay(&vec![0; 16 + n], &Config::default()).stats;
        assert_eq!((s.records, s.syn, s.truncated_bytes, s.anomalies()), (1, 1, n, 1));
    }
}

#[test]
fn time_validation() {
    assert!(decode(&raw(0, 999_999, 0, 0, 0)).is_ok());
    let data = [raw(9, 1_000_000, 1, 1, 1), raw(1, 0, 0, 0, 0)].concat();
    let s = replay(&data, &Config::default()).stats;
    assert_eq!((s.invalid_usec, s.syn, s.backwards), (1, 1, 0));
}

#[test]
fn separate_types() {
    let data = [raw(1, 0, 0, 0, 0), raw(1, 0, 4, 163, 1), raw(1, 0, 1, 163, 2)].concat();
    let s = replay(&data, &Config::default()).stats;
    assert_eq!((s.syn, s.other, s.key, s.dangling_press), (1, 1, 1, 0));
}

#[test]
fn backward_protects_state() {
    let r = keys(&[(1100, 1), (1099, 0), (900, 0), (1200, 0)]);
    assert_eq!(r.stats.backwards, 2);
    assert_eq!(r.events[0].duration_ms, 100);
}

#[test]
fn seconds_wrap_and_stale_frame() {
    let data = [raw(u32::MAX, 900_000, 1, 1, 1), raw(0, 0, 0, 0, 0),
                raw(u32::MAX, 990_000, 1, 1, 0), raw(0, 100_000, 1, 1, 0)].concat();
    let r = replay(&data, &Config::default());
    assert_eq!((r.stats.wraps, r.stats.backwards), (1, 1));
    assert_eq!(r.events[0].duration_ms, 200);
    assert_eq!(r.events[0].timestamp_ms, (1u64 << 32) * 1000 + 100);
}

#[test]
fn ambiguous_jump() {
    let data = [raw(0, 0, 0, 0, 0), raw(1 << 31, 0, 0, 0, 0)].concat();
    assert_eq!(replay(&data, &Config::default()).stats.backwards, 1);
}

#[test]
fn repeated_down_keeps_origin() {
    let r = keys(&[(0, 1), (20, 1), (600, 0)]);
    assert_eq!(r.stats.bounce_press, 1);
    assert_eq!(r.events[0].target, Target::Drop);
    assert_eq!(r.events[1].gesture, LongPress);
}

#[test]
fn release_bounce() {
    let r = keys(&[(0, 1), (110, 0), (149, 0)]);
    assert_eq!(r.stats.bounce_release, 1);
    assert_eq!(r.events[0].duration_ms, 110);
    assert_eq!(r.events[1].gesture, DebouncedDrop);
}

#[test]
fn bounce_pair_merges() {
    let r = keys(&[(10, 1), (100, 0), (139, 1), (610, 0)]);
    assert_eq!((r.stats.bounce_release, r.stats.bounce_press, r.stats.dropped()), (1, 1, 2));
    assert_eq!(r.events[2].duration_ms, 600);
    assert_eq!(r.events[2].gesture, LongPress);
}

#[test]
fn window_exclusive() {
    let r = keys(&[(0, 1), (1, 0), (41, 1), (44, 0)]);
    assert_eq!(r.events.len(), 2);
    assert_eq!(r.stats.dropped(), 0);
}

#[test]
fn custom_timing() {
    let cfg = Config { debounce_ms: 0, long_ms: 10, ..Config::default() };
    let r = stream(&[(0, 1, 1), (10, 1, 0), (10, 1, 1), (11, 1, 0)], &cfg);
    assert_eq!(r.events[0].gesture, LongPress);
    assert_eq!(r.events[1].gesture, ShortPress);
}

#[test]
fn repeat_is_not_press() {
    let r = keys(&[(0, 2), (100, 1), (650, 2), (700, 0)]);
    assert_eq!((r.stats.repeats, r.events.len(), r.events[0].duration_ms), (2, 1, 600));
}

#[test]
fn invalid_value() {
    let r = keys(&[(0, -1), (1, 3)]);
    assert_eq!(r.stats.invalid_value, 2);
    assert!(r.events.is_empty());
}

#[test]
fn dangling() {
    let r = keys(&[(1, 1), (700, 2)]);
    assert_eq!(r.stats.dangling_press, 1);
    assert!(r.events.is_empty());
}

#[test]
fn orphan_up() {
    let r = keys(&[(0, 0), (1, 1), (2, 0)]);
    assert_eq!(r.stats.unmatched_release, 1);
    assert_eq!(r.events.len(), 1);
}

#[test]
fn submillisecond_boundary() {
    let data = [raw(0, 1, 1, 1, 1), raw(0, 600_000, 1, 1, 0)].concat();
    let r = replay(&data, &Config::default());
    assert_eq!((r.events[0].gesture, r.events[0].duration_ms), (ShortPress, 599));
}

#[test]
fn long_inclusive() {
    assert_eq!(keys(&[(0, 1), (600, 0)]).events[0].gesture, LongPress);
}

#[test]
fn tied_releases_keep_input_order() {
    let r = stream(&[(0, 163, 1), (0, 165, 1), (5, 165, 0), (5, 163, 0)], &Config::default());
    assert_eq!((r.events[0].code, r.events[1].code), (165, 163));
}

#[test]
fn excessive_epochs_do_not_overflow() {
    let data: Vec<_> = (0u32..10_000).flat_map(|n| {
        raw(n.wrapping_mul(i32::MAX as u32), 0, EV_SYN, 0, 0)
    }).collect();
    assert!(replay(&data, &Config::default()).stats.time_overflow > 0);
}

#[test]
fn concurrent_buttons() {
    let r = stream(&[(0, 163, 1), (2, 165, 1), (5, 165, 0), (601, 163, 0)], &Config::default());
    assert_eq!((r.events[0].key, r.events[1].key), (Key::Previous, Key::Next));
}

#[test]
fn defaults_and_aliases() {
    use Key::*;
    for (code, key) in [(163, Next), (165, Previous), (164, PlayPause), (444, Pickup),
                        (169, Pickup), (445, Hangup), (582, Voice), (217, Voice),
                        (373, Src), (148, Src), (65535, Unknown(65535))] {
        assert_eq!(default_key(code), key);
    }
}

#[test]
fn overrides_replace_only_one_code() {
    let mut cfg = Config::default();
    cfg.overrides.insert(163, Key::Voice);
    cfg.overrides.insert(9, Key::Pickup);
    let r = stream(&[(0, 163, 1), (1, 163, 0), (2, 9, 1), (3, 9, 0)], &cfg);
    assert_eq!((r.events[0].key, r.events[1].key), (Key::Voice, Key::Pickup));
}

#[test]
fn foreground_matrix() {
    for (mode, target) in [(Mode::Native, Target::Native), (Mode::HiCar, Target::HiCar),
                           (Mode::CarPlay, Target::CarPlay)] {
        let cfg = Config { mode, ..Config::default() };
        for key in [Key::Next, Key::Previous, Key::PlayPause, Key::Voice, Key::Pickup, Key::Hangup] {
            assert_eq!(cfg.route(key, ShortPress), target);
            assert_eq!(cfg.route(key, LongPress), target);
            assert_eq!(cfg.route(key, DebouncedDrop), Target::Drop);
        }
        assert_eq!(cfg.route(Key::Unknown(42), ShortPress), Target::Native);
    }
}

#[test]
fn call_priority() {
    let cfg = Config { mode: Mode::HiCar, call_active: true, call_mode: Some(Mode::CarPlay),
                       ..Config::default() };
    assert_eq!(cfg.route(Key::Pickup, ShortPress), Target::CarPlay);
    assert_eq!(cfg.route(Key::Hangup, LongPress), Target::CarPlay);
    assert_eq!(cfg.route(Key::Next, ShortPress), Target::HiCar);
    assert_eq!(cfg.route(Key::Pickup, DebouncedDrop), Target::Drop);
}

#[test]
fn src_hint() {
    let cfg = Config { mode: Mode::CarPlay, ..Config::default() };
    let r = stream(&[(0, 373, 1), (5, 373, 0), (6, 148, 1), (606, 148, 0)], &cfg);
    assert!(!r.events[0].switch_hint);
    assert!(r.events[1].switch_hint);
    assert!(r.events.iter().all(|e| e.target == Target::Native));
}

#[test]
fn escaping() {
    assert_eq!(quote("键\"\\\t\n\r\0\u{1f}"), r#""键\"\\\t\n\r\u0000\u001f""#);
}
