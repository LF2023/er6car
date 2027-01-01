//! Physical screen pixels and frame pixels both start at the top left.

pub const SCREEN_WIDTH: u16 = 960;
pub const SCREEN_HEIGHT: u16 = 1280;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    frame: (u16, u16),
    rect: (u16, u16, u16, u16),
}

impl Viewport {
    /// Aspect fit, rounding down. Reject zero or subpixel dimensions.
    pub fn new(width: u16, height: u16) -> Option<Self> {
        let (w, h) = (u32::from(width), u32::from(height));
        let (sw, sh) = (u32::from(SCREEN_WIDTH), u32::from(SCREEN_HEIGHT));
        if w == 0 || h == 0 {
            return None;
        }
        let (rw, rh) = if w * sh >= h * sw {
            (sw, h * sw / w)
        } else {
            (w * sh / h, sh)
        };
        if rw == 0 || rh == 0 {
            return None;
        }
        Some(Self {
            frame: (width, height),
            rect: (
                ((sw - rw) / 2) as u16,
                ((sh - rh) / 2) as u16,
                rw as u16,
                rh as u16,
            ),
        })
    }

    /// Physical (left, top, width, height) to use for rendering too.
    pub fn rect(&self) -> (u16, u16, u16, u16) {
        self.rect
    }

    pub fn map_touch(&self, px: u16, py: u16) -> Option<(u16, u16)> {
        let (left, top, w, h) = self.rect;
        let x = px.checked_sub(left)?;
        let y = py.checked_sub(top)?;
        if x >= w || y >= h {
            return None;
        }
        Some((scale(x, w, self.frame.0), scale(y, h, self.frame.1)))
    }

    /// Normalize the mapped frame pixel, including both endpoints.
    pub fn normalized(&self, px: u16, py: u16) -> Option<(f32, f32)> {
        let (x, y) = self.map_touch(px, py)?;
        Some((
            f32::from(x) / f32::from((self.frame.0 - 1).max(1)),
            f32::from(y) / f32::from((self.frame.1 - 1).max(1)),
        ))
    }
}

fn scale(pixel: u16, span: u16, target: u16) -> u16 {
    let last = u32::from((span - 1).max(1));
    ((u32::from(pixel) * u32::from(target - 1) + last / 2) / last) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_is_identity() {
        let v = Viewport::new(960, 1280).unwrap();
        assert_eq!(v.rect(), (0, 0, 960, 1280));
        for p in [(0, 0), (480, 640), (959, 1279)] {
            assert_eq!(v.map_touch(p.0, p.1), Some(p));
        }
        assert_eq!(v.map_touch(960, 0), None);
        assert_eq!(v.map_touch(0, 1280), None);
    }

    #[test]
    fn landscape_rejects_both_bars() {
        let v = Viewport::new(960, 640).unwrap();
        assert_eq!(v.rect(), (0, 320, 960, 640));
        for y in [0, 319, 960, 1279] {
            assert_eq!(v.map_touch(480, y), None);
            assert_eq!(v.normalized(480, y), None);
        }
        assert_eq!(v.map_touch(0, 320), Some((0, 0)));
        assert_eq!(v.map_touch(959, 959), Some((959, 639)));
        assert_eq!(v.map_touch(480, 640), Some((480, 320)));
    }

    #[test]
    fn scaled_frame_preserves_endpoints() {
        let v = Viewport::new(1920, 1280).unwrap();
        assert_eq!(v.normalized(0, 320), Some((0.0, 0.0)));
        assert_eq!(v.map_touch(959, 959), Some((1919, 1279)));
        assert_eq!(v.normalized(959, 959), Some((1.0, 1.0)));
        let (x, y) = v.normalized(480, 640).unwrap();
        assert!((x - 0.5).abs() < 0.002 && (y - 0.5).abs() < 0.002);
    }

    #[test]
    fn tall_frame_rejects_side_bars() {
        let v = Viewport::new(640, 1280).unwrap();
        assert_eq!(v.rect(), (160, 0, 640, 1280));
        assert_eq!(v.map_touch(159, 640), None);
        assert_eq!(v.map_touch(800, 640), None);
        assert_eq!(v.map_touch(799, 640), Some((639, 640)));
    }

    #[test]
    fn degenerate_sizes_are_safe() {
        assert!(Viewport::new(0, 10).is_none());
        assert!(Viewport::new(1, 0).is_none());
        assert!(Viewport::new(u16::MAX, 1).is_none());
        assert_eq!(Viewport::new(1, 1).unwrap().normalized(480, 640), Some((0.0, 0.0)));
    }
}
