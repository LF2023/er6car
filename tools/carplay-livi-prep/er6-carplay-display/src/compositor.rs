use crate::{pixels, Error};

pub const WIDTH: usize = 960;
pub const HEIGHT: usize = 1280;
pub const CANVAS_BYTES: usize = WIDTH * HEIGHT * 4;

/// Half-open bounds, always nonempty and contained in the physical display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    pub fn new(x: usize, y: usize, w: usize, h: usize) -> Result<Self, Error> {
        if x >= WIDTH || y >= HEIGHT || w == 0 || h == 0 || w > WIDTH - x || h > HEIGHT - y {
            return Err(Error::Viewport);
        }
        Ok(Self { x, y, w, h })
    }

    pub fn insets(top: usize, bottom: usize) -> Result<Self, Error> {
        if top >= HEIGHT || bottom >= HEIGHT - top {
            return Err(Error::Viewport);
        }
        Self::new(0, top, WIDTH, HEIGHT - top - bottom)
    }

    pub fn xywh(self) -> (usize, usize, usize, usize) {
        (self.x, self.y, self.w, self.h)
    }

    pub fn fit(self, width: usize, height: usize) -> Result<Self, Error> {
        pixels(width, height)?;
        let (w, h) = if width * self.h >= height * self.w {
            (self.w, (height * self.w / width).max(1))
        } else {
            ((width * self.h / height).max(1), self.h)
        };
        Self::new(self.x + (self.w - w) / 2, self.y + (self.h - h) / 2, w, h)
    }
}

impl Default for Rect {
    fn default() -> Self {
        Self { x: 0, y: 80, w: WIDTH, h: 1080 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Filter {
    Nearest,
    Bilinear,
}

// Sample destination pixel centers. Q8 fractions, clamped source edges.
#[derive(Clone, Copy)]
struct Sample(usize, usize, u32);

fn sample(i: usize, src: usize, dst: usize, filter: Filter) -> Sample {
    let center = (2 * i + 1) * src;
    match filter {
        Filter::Nearest => {
            let p = center / (2 * dst);
            Sample(p, p, 0)
        }
        Filter::Bilinear => {
            let q = (center * 128 / dst).saturating_sub(128);
            let p = q >> 8;
            Sample(p, (p + 1).min(src - 1), (q & 255) as u32)
        }
    }
}

/// Clear only the safe area's padding to opaque black. Return the touch target.
pub fn blit(
    src: &[u8],
    width: usize,
    height: usize,
    canvas: &mut [u8],
    safe: Rect,
    filter: Filter,
) -> Result<Rect, Error> {
    let dst = safe.fit(width, height)?;
    if src.len() != width * height * 4 || canvas.len() != CANVAS_BYTES {
        return Err(Error::Length);
    }
    let xs: Vec<_> = (0..dst.w).map(|x| sample(x, width, dst.w, filter)).collect();
    for y in safe.y..safe.y + safe.h {
        let start = (y * WIDTH + safe.x) * 4;
        let row = &mut canvas[start..start + safe.w * 4];
        if y < dst.y || y >= dst.y + dst.h {
            black(row);
            continue;
        }
        let (left, rest) = row.split_at_mut((dst.x - safe.x) * 4);
        let (active, right) = rest.split_at_mut(dst.w * 4);
        black(left);
        black(right);
        let Sample(y0, y1, fy) = sample(y - dst.y, height, dst.h, filter);
        for (out, &Sample(x0, x1, fx)) in active.chunks_exact_mut(4).zip(&xs) {
            let a = (y0 * width + x0) * 4;
            if fx == 0 && fy == 0 {
                out.copy_from_slice(&src[a..a + 4]);
                continue;
            }
            let b = (y1 * width + x0) * 4;
            let step = (x1 - x0) * 4;
            for c in 0..3 {
                let mix = |i: usize| {
                    u32::from(src[i + c]) * (256 - fx) + u32::from(src[i + step + c]) * fx
                };
                out[c] = ((mix(a) * (256 - fy) + mix(b) * fy + 32768) >> 16) as u8;
            }
            out[3] = 255;
        }
    }
    Ok(dst)
}

fn black(row: &mut [u8]) {
    for pixel in row.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 0, 255]);
    }
}
