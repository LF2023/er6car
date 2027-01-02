use super::*;
fn frame() -> Vec<u8> {
    let mut data = vec![];
    send(&mut data, 7, 99, b"abc").unwrap();
    data
}
#[test]
fn wire_order() {
    assert_eq!(
        frame(),
        [0, 0, 0, 15, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 99, 97, 98, 99]
    );
}
#[test]
fn round_trip() {
    let mut b = vec![];
    assert_eq!(
        receive(&mut frame().as_slice(), &mut b).unwrap(),
        Some((7, 99))
    );
    assert_eq!(b, b"abc");
}
#[test]
fn maximum() {
    let mut data = vec![];
    let body = vec![1; MAX_PAYLOAD];
    send(&mut data, u32::MAX, u64::MAX, &body).unwrap();
    let mut b = vec![];
    assert_eq!(
        receive(&mut data.as_slice(), &mut b).unwrap(),
        Some((u32::MAX, u64::MAX))
    );
    assert_eq!(b, body);
}
#[test]
fn oversized_send() {
    assert!(send(&mut vec![], 0, 0, &vec![0; MAX_PAYLOAD + 1]).is_err());
}
#[test]
fn empty_send() {
    assert!(send(&mut vec![], 0, 0, &[]).is_err());
}
#[test]
fn invalid_prefix() {
    for n in [0u32, 12, MAX_PAYLOAD as u32 + 13, u32::MAX] {
        let mut b = vec![];
        assert_eq!(
            receive(&mut n.to_be_bytes().as_slice(), &mut b)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(b.capacity(), 0);
    }
}
#[test]
fn truncated() {
    let f = frame();
    for n in 1..f.len() {
        assert_eq!(
            receive(&mut &f[..n], &mut vec![]).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }
}
#[test]
fn consecutive() {
    let data = frame().repeat(2);
    let mut r = data.as_slice();
    for expected in [Some((7, 99)), Some((7, 99)), None] {
        assert_eq!(receive(&mut r, &mut vec![]).unwrap(), expected);
    }
}
