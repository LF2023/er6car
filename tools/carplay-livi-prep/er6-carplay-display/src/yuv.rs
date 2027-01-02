//! Tightly packed 8-bit 4:2:0 planes, limited range, opaque BGRX output.
use crate::{pixels, Error};

#[derive(Clone, Copy, Debug)]
pub enum Format {
    Nv12,
    Yuv420p,
}

#[derive(Clone, Copy, Debug)]
pub enum Matrix {
    Bt601,
    Bt709,
}

/// All lengths must be exact. On error the destination remains unchanged.
pub fn convert(
    width: usize,
    height: usize,
    format: Format,
    matrix: Matrix,
    input: &[u8],
    output: &mut [u8],
) -> Result<(), Error> {
    let n = pixels(width, height)?;
    if (width | height) & 1 != 0 {
        return Err(Error::Dimensions);
    }
    if input.len() != n + n / 2 || output.len() != 4 * n {
        return Err(Error::Length);
    }
    let (y, uv) = input.split_at(n);
    // Q8 coefficients. Reuse chroma contributions for a 2x2 block.
    let (rv, gu, gv, bu) = match matrix {
        Matrix::Bt601 => (409, 100, 208, 516),
        Matrix::Bt709 => (459, 55, 136, 541),
    };
    let channel = |x: i32| (x >> 8).clamp(0, 255) as u8;
    for row in (0..height).step_by(2) {
        for col in (0..width).step_by(2) {
            let k = (row / 2) * (width / 2) + col / 2;
            let (u, v) = match format {
                Format::Nv12 => (uv[2 * k], uv[2 * k + 1]),
                Format::Yuv420p => (uv[k], uv[n / 4 + k]),
            };
            let u = i32::from(u) - 128;
            let v = i32::from(v) - 128;
            let (b, g, r) = (bu * u, -gu * u - gv * v, rv * v);
            let start = row * width + col;
            for i in [start, start + 1, start + width, start + width + 1] {
                let l = 298 * (i32::from(y[i]) - 16) + 128;
                output[4 * i..4 * i + 4].copy_from_slice(&[
                    channel(l + b), channel(l + g), channel(l + r), 255,
                ]);
            }
        }
    }
    Ok(())
}
