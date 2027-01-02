pub const SCREEN: Viewport = Viewport { left: 0, top: 0, width: 960, height: 1280 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

impl Viewport {
    pub fn new(left: i32, top: i32, width: i32, height: i32) -> Option<Self> {
        if !(2..=SCREEN.width).contains(&width)
            || !(2..=SCREEN.height).contains(&height)
            || !(0..=SCREEN.width - width).contains(&left)
            || !(0..=SCREEN.height - height).contains(&top)
        {
            return None;
        }
        Some(Self { left, top, width, height })
    }
}

fn axis(pixel: i32, start: i32, size: i32) -> u32 {
    let offset = pixel.clamp(start, start + size - 1) - start;
    if offset == size - 1 {
        10000
    } else {
        (offset * 10000 / size) as u32
    }
}

pub fn map_touch(x: i32, y: i32, viewport: Option<Viewport>) -> (u32, u32) {
    let v = viewport.unwrap_or(SCREEN);
    (axis(x, v.left, v.width), axis(y, v.top, v.height))
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Down = 14,
    Move = 15,
    Up = 16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchEvent {
    pub action: Action,
    pub x_norm: u32,
    pub y_norm: u32,
    pub flags: u32,
}

impl TouchEvent {
    pub fn encode(self) -> [u8; 16] {
        let mut bytes = [0; 16];
        let fields = [self.action as u32, self.x_norm, self.y_norm, self.flags];
        for (dst, value) in bytes.chunks_exact_mut(4).zip(fields) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; 16] = bytes.try_into().ok()?;
        let mut words = bytes.chunks_exact(4);
        let mut next = || Some(u32::from_le_bytes(words.next()?.try_into().ok()?));
        let action = match next()? {
            14 => Action::Down,
            15 => Action::Move,
            16 => Action::Up,
            _ => return None,
        };
        let event = Self { action, x_norm: next()?, y_norm: next()?, flags: next()? };
        (event.x_norm <= 10000 && event.y_norm <= 10000).then_some(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners() {
        assert_eq!(map_touch(0, 0, None), (0, 0));
        assert_eq!(map_touch(959, 1279, None), (10000, 10000));
        assert_eq!(map_touch(959, 0, None), (10000, 0));
        assert_eq!(map_touch(0, 1279, None), (0, 10000));
    }

    #[test]
    fn center() {
        assert_eq!(map_touch(480, 640, None), (5000, 5000));
    }

    #[test]
    fn clamp_extremes() {
        assert_eq!(map_touch(i32::MIN, i32::MAX, None), (0, 10000));
    }

    #[test]
    fn inset_bars() {
        let v = Viewport::new(0, 80, 960, 1080).unwrap();
        for (y, expected) in [(0, 0), (80, 0), (620, 5000), (1159, 10000), (1279, 10000)] {
            assert_eq!(map_touch(480, y, Some(v)), (5000, expected));
        }
    }

    #[test]
    fn horizontal_insets() {
        let v = Viewport::new(80, 0, 800, 1280).unwrap();
        assert_eq!(map_touch(79, 0, Some(v)), (0, 0));
        assert_eq!(map_touch(879, 0, Some(v)), (10000, 0));
    }

    #[test]
    fn reject_invalid_rect() {
        assert!(Viewport::new(0, 80, 960, 1280).is_none());
        assert!(Viewport::new(0, 0, 0, 1).is_none());
        assert!(Viewport::new(i32::MAX, 0, i32::MIN, 100).is_none());
    }

    #[test]
    fn wire_roundtrip() {
        for (action, code) in [(Action::Down, 14), (Action::Move, 15), (Action::Up, 16)] {
            let e = TouchEvent { action, x_norm: 5000, y_norm: 10000, flags: 0x12345678 };
            let wire = [code, 0, 0, 0, 136, 19, 0, 0, 16, 39, 0, 0, 120, 86, 52, 18];
            assert_eq!(e.encode(), wire);
            assert_eq!(TouchEvent::decode(&wire), Some(e));
        }
    }

    #[test]
    fn invalid_wire() {
        assert_eq!(TouchEvent::decode(&[14; 15]), None);
        assert_eq!(TouchEvent::decode(&[0; 16]), None);
        let mut bytes = [0; 16];
        bytes[0] = 14;
        bytes[6] = 1;
        assert_eq!(TouchEvent::decode(&bytes), None);
    }
}
