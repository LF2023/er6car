//! Pixel centers use inclusive endpoints. Normalized coordinates refer to the whole stream.
pub const WIDTH: i64 = 960;
pub const HEIGHT: i64 = 1280;
pub const MAX_TOUCHES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Letterbox,
    Crop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    ZeroDimension,
    TooManyTouches,
    DuplicateId,
    NonFinite,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch<T> {
    pub id: u8,
    pub x: T,
    pub y: T,
}

#[derive(Clone, Copy, Debug)]
pub struct Viewport(Rect);

impl Viewport {
    pub fn new(w: u32, h: u32, mode: Mode) -> Result<Self, Error> {
        if w == 0 || h == 0 {
            return Err(Error::ZeroDimension);
        }
        let (w, h) = (i64::from(w), i64::from(h));
        let wide = w * HEIGHT >= h * WIDTH;
        let (width, height) = if wide == (mode == Mode::Letterbox) {
            (WIDTH, ((h * WIDTH + w / 2) / w).max(1))
        } else {
            (((w * HEIGHT + h / 2) / h).max(1), HEIGHT)
        };
        Ok(Self(Rect {
            x: (WIDTH - width).div_euclid(2),
            y: (HEIGHT - height).div_euclid(2),
            width,
            height,
        }))
    }

    /// Full rendered rectangle, including any portions clipped by the screen.
    pub fn rect(&self) -> Rect {
        self.0
    }

    pub fn normalize(&self, x: i64, y: i64) -> (f64, f64) {
        fn axis(p: i64, start: i64, size: i64, limit: i64) -> f64 {
            let offset = (p.clamp(0, limit - 1) - start).clamp(0, size - 1);
            offset as f64 / (size - 1).max(1) as f64
        }
        let r = self.0;
        (axis(x, r.x, r.width, WIDTH), axis(y, r.y, r.height, HEIGHT))
    }

    pub fn pixel(&self, x: f64, y: f64) -> Result<(i64, i64), Error> {
        if !x.is_finite() || !y.is_finite() {
            return Err(Error::NonFinite);
        }
        fn axis(p: f64, start: i64, size: i64, limit: i64) -> i64 {
            let offset = (p.clamp(0.0, 1.0) * (size - 1) as f64).round() as i64;
            (start + offset).clamp(0, limit - 1)
        }
        let r = self.0;
        Ok((axis(x, r.x, r.width, WIDTH), axis(y, r.y, r.height, HEIGHT)))
    }

    pub fn normalize_touches(&self, points: &[Touch<i64>]) -> Result<Vec<Touch<f64>>, Error> {
        map_points(points, |x, y| Ok(self.normalize(x, y)))
    }

    pub fn pixel_touches(&self, points: &[Touch<f64>]) -> Result<Vec<Touch<i64>>, Error> {
        map_points(points, |x, y| self.pixel(x, y))
    }
}

fn map_points<T: Copy, U>(
    points: &[Touch<T>],
    map: impl Fn(T, T) -> Result<(U, U), Error>,
) -> Result<Vec<Touch<U>>, Error> {
    if points.len() > MAX_TOUCHES {
        return Err(Error::TooManyTouches);
    }
    let mut result = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        if points[..i].iter().any(|prev| prev.id == p.id) {
            return Err(Error::DuplicateId);
        }
        let (x, y) = map(p.x, p.y)?;
        result.push(Touch { id: p.id, x, y });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{Mode::*, *};

    #[test]
    fn portrait_endpoints_and_clamping() {
        let v = Viewport::new(960, 1280, Letterbox).unwrap();
        assert_eq!(v.normalize(i64::MIN, i64::MAX), (0.0, 1.0));
        assert_eq!(v.pixel(1.5, -0.5), Ok((959, 0)));
        assert_eq!(v.pixel(0.5, 0.5), Ok((480, 640)));
    }

    #[test]
    fn landscape_bars() {
        let v = Viewport::new(1280, 720, Letterbox).unwrap();
        assert_eq!(v.rect(), Rect { x: 0, y: 370, width: 960, height: 540 });
        assert_eq!(v.normalize(959, 100), (1.0, 0.0));
        assert_eq!(v.pixel(1.0, 1.0), Ok((959, 909)));
        assert_eq!(v.normalize(0, 1279), (0.0, 1.0));
    }

    #[test]
    fn reference_aspect_ratio() {
        let v = Viewport::new(960, 640, Letterbox).unwrap();
        assert_eq!(v.pixel(0.0, 0.0), Ok((0, 320)));
        assert_eq!(v.pixel(1.0, 1.0), Ok((959, 959)));
    }

    #[test]
    fn crop_preserves_visible_subset() {
        let v = Viewport::new(1280, 720, Crop).unwrap();
        assert_eq!(v.rect().x, -658);
        assert_eq!(v.rect().width, 2276);
        assert_eq!(v.normalize(0, 0), (658.0 / 2275.0, 0.0));
        assert_eq!(v.pixel(0.0, 1.0), Ok((0, 1279)));
        let tall = Viewport::new(480, 1280, Crop).unwrap();
        assert_eq!(tall.rect().y, -640);
    }

    #[test]
    fn five_fingers_round_trip() {
        let points: Vec<_> = (0..5).map(|id| Touch {
            id, x: i64::from(id) * 200, y: 400,
        }).collect();
        for mode in [Crop, Letterbox] {
            let v = Viewport::new(1280, 720, mode).unwrap();
            let norm = v.normalize_touches(&points).unwrap();
            assert_eq!(v.pixel_touches(&norm).unwrap(), points);
        }
    }

    #[test]
    fn invalid_touch_frames() {
        let v = Viewport::new(960, 1280, Crop).unwrap();
        let p = Touch { id: 1, x: 0, y: 1 };
        assert_eq!(v.normalize_touches(&[p; 6]), Err(Error::TooManyTouches));
        assert_eq!(v.normalize_touches(&[p; 2]), Err(Error::DuplicateId));
        assert_eq!(v.pixel(f64::NAN, 1.0), Err(Error::NonFinite));
        assert!(v.pixel_touches(&[]).unwrap().is_empty());
    }

    #[test]
    fn extreme_dimensions() {
        assert!(Viewport::new(0, 720, Crop).is_err());
        assert!(Viewport::new(1, 0, Letterbox).is_err());
        let v = Viewport::new(u32::MAX, 1, Letterbox).unwrap();
        assert_eq!(v.rect().height, 1);
        assert_eq!(v.normalize(959, 1279), (1.0, 0.0));
    }
}
