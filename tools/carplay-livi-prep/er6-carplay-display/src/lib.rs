#![forbid(unsafe_code)]

pub mod compositor;
pub mod evdev;
pub mod yuv;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Dimensions,
    Length,
    Viewport,
    Calibration,
    InvalidSlot,
    InvalidTrackingId,
    SyncLost,
    Truncated,
    Closed,
}

fn pixels(width: usize, height: usize) -> Result<usize, Error> {
    if !(1..=1920).contains(&width) || !(1..=1920).contains(&height) {
        return Err(Error::Dimensions);
    }
    Ok(width * height)
}
